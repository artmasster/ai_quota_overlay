//! Google Antigravity quota, read through the official Antigravity CLI (`agy usage --json`).
//!
//! Unlike the browser-signed services, Antigravity shares a single local sign-in across Antigravity App, IDE
//! extensions and `agy` CLI. Calling `agy usage --json` stays on Google's documented path without storing or
//! proxying Google OAuth tokens, at the cost of requiring `agy` CLI (v1.5.22+) and tracking one local account.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::store::{self, Saved};
use super::{js_number, parse_date_ms, qerr, FetchErr, Res};
use crate::model::{QErr, Quota, Win};

/// How long `agy usage --json` is given before being killed.
const TIMEOUT: Duration = Duration::from_secs(20);
const H: f64 = 3600.0;
const D: f64 = 24.0 * H;

/// Identifier stored in `accounts.json` (`email` field) so repeated "+ Antigravity" clicks update the single local
/// entry instead of creating duplicates.
pub(crate) const LOCAL_WHO: &str = "agy CLI";

/// Official one-line install command for the current platform.
pub fn install_cmd() -> &'static str {
    if cfg!(windows) {
        "irm https://antigravity.google/cli/install.ps1 | iex"
    } else {
        "curl -fsSL https://antigravity.google/cli/install.sh | bash"
    }
}

/// Finds the `agy` binary: `QUOTA_OVERLAY_AGY_BIN`, then `PATH`, then the official installer's default folder
/// (so it works immediately after installing even before `PATH` is refreshed).
pub(crate) fn find_agy() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("QUOTA_OVERLAY_AGY_BIN").filter(|v| !v.is_empty()).map(PathBuf::from) {
        return p.is_file().then_some(p);
    }
    let names: &[&str] = if cfg!(windows) { &["agy.exe", "agy.cmd"] } else { &["agy"] };
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for n in names {
                let p = dir.join(n);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    for p in default_paths() {
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn default_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let home = crate::settings::home();
    if cfg!(windows) {
        if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()).map(PathBuf::from) {
            out.push(local.join("agy").join("bin").join("agy.exe"));
        }
        out.push(home.join("AppData").join("Local").join("agy").join("bin").join("agy.exe"));
    } else {
        out.push(home.join(".local").join("bin").join("agy"));
        out.push(PathBuf::from("/usr/local/bin/agy"));
        if cfg!(target_os = "macos") {
            out.push(PathBuf::from("/opt/homebrew/bin/agy"));
        }
    }
    out
}

/// Spawns `bin usage --json` without flashing a console window on Windows, returning `(exit_code, stdout, stderr)`.
///
/// `AGY_CLI_DISABLE_AUTO_UPDATE=true` stops `agy` from spawning its detached `--bg-updater` child (which otherwise
/// runs `agy --version` without `CREATE_NO_WINDOW` and briefly flashes a terminal window on Windows).
fn run_agy(bin: &Path) -> Res<(Option<i32>, Vec<u8>, Vec<u8>)> {
    crate::http::log_request("CLI", "agy usage --json");
    let mut cmd = Command::new(bin);
    cmd.args(["usage", "--json"])
        .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(qerr("agyNotFound")),
        Err(e) => return Err(FetchErr::Unexpected(e.to_string())),
    };
    let mut out_pipe = child.stdout.take();
    let mut err_pipe = child.stderr.take();
    let t_out = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut r) = out_pipe.take() {
            let _ = r.read_to_end(&mut buf);
        }
        buf
    });
    let t_err = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut r) = err_pipe.take() {
            let _ = r.read_to_end(&mut buf);
        }
        buf
    });
    let deadline = Instant::now() + TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = t_out.join();
                let _ = t_err.join();
                return Err(qerr("agyTimeout"));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = t_out.join();
                let _ = t_err.join();
                return Err(FetchErr::Unexpected(e.to_string()));
            }
        }
    };
    let stdout = t_out.join().unwrap_or_default();
    let stderr = t_err.join().unwrap_or_default();
    Ok((status.code(), stdout, stderr))
}

/// Shortens Antigravity group names for chips, panel headers and ring labels.
fn group_label(raw: &str) -> String {
    let t = raw.trim();
    let low = t.to_ascii_lowercase();
    if low == "gemini models" {
        return "Gemini".into();
    }
    if low == "claude and gpt models" {
        return "Claude/GPT".into();
    }
    if let Some(prefix) = t.strip_suffix(" models").or_else(|| t.strip_suffix(" Models")) {
        let p = prefix.trim();
        if !p.is_empty() {
            return p.to_string();
        }
    }
    t.to_string()
}

/// Parses `bucket.window` ("5h", "weekly", "daily", "24h", "7d", …) into seconds.
fn parse_window_span(w: &str) -> Option<f64> {
    let s = w.trim().to_ascii_lowercase();
    match s.as_str() {
        "weekly" | "week" => return Some(7.0 * D),
        "daily" | "day" => return Some(D),
        _ => {}
    }
    if let Some(h) = s.strip_suffix('h').and_then(|n| n.parse::<f64>().ok()).filter(|n| *n > 0.0) {
        return Some(h * H);
    }
    if let Some(d) = s.strip_suffix('d').and_then(|n| n.parse::<f64>().ok()).filter(|n| *n > 0.0) {
        return Some(d * D);
    }
    None
}

/// Maps CLI error text into a known `FetchErr` when recognisable.
fn classify_error(text: &str) -> FetchErr {
    let low = text.to_ascii_lowercase();
    if low.contains("api key") || low.contains("aistudio") {
        return qerr("agyApiKey");
    }
    if low.contains("unknown command")
        || low.contains("unknown subcommand")
        || low.contains("unrecognized")
        || low.contains("usage of agy")
    {
        return qerr("agyUpdate");
    }
    if low.contains("not signed in")
        || low.contains("not logged in")
        || low.contains("sign in")
        || low.contains("unauthenticated")
        || low.contains("authenticate")
        || low.contains("no credentials")
        || low.contains("login required")
    {
        return qerr("agyNotLoggedIn");
    }
    if low.contains("429") || low.contains("too many requests") || low.contains("rate limit") {
        return FetchErr::Quota(QErr::rate_limited(None));
    }
    if low.contains("no such host")
        || low.contains("dial tcp")
        || low.contains("connection refused")
        || low.contains("network is unreachable")
        || low.contains("offline")
        || low.contains("dns")
    {
        return FetchErr::Offline;
    }
    let line = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("agy usage failed");
    FetchErr::Unexpected(line.chars().take(180).collect())
}

/// Parses `agy usage --json` output into a [`Quota`].
pub(crate) fn parse_usage(stdout: &[u8], stderr: &[u8], ok_exit: bool) -> Res<Quota> {
    let combined = || {
        let e = String::from_utf8_lossy(stderr);
        let o = String::from_utf8_lossy(stdout);
        if e.trim().is_empty() { o.into_owned() } else { format!("{e}\n{o}") }
    };
    let Ok(v) = serde_json::from_slice::<Value>(stdout) else {
        return Err(classify_error(&combined()));
    };
    let status = v.get("status").and_then(Value::as_str).unwrap_or_default();
    if !status.eq_ignore_ascii_case("SUCCESS") || !ok_exit {
        let msg = v
            .get("error")
            .and_then(Value::as_str)
            .or_else(|| v.get("response").and_then(Value::as_str))
            .filter(|s| !s.trim().is_empty())
            .map(String::from)
            .unwrap_or_else(combined);
        return Err(classify_error(&msg));
    }
    let Some(groups) = v.pointer("/command/data/groups").and_then(Value::as_array) else {
        let msg = v.get("response").and_then(Value::as_str).unwrap_or("");
        if !msg.trim().is_empty() {
            return Err(classify_error(msg));
        }
        return Err(FetchErr::Unexpected("agy usage returned no quota groups".into()));
    };

    let mut windows = Vec::new();
    for (gi, g) in groups.iter().enumerate() {
        let raw_group = g.get("name").and_then(Value::as_str).unwrap_or("");
        let label = group_label(raw_group);
        let Some(buckets) = g.get("buckets").and_then(Value::as_array) else { continue };
        let mut group_wins: Vec<Win> = Vec::new();
        for (bi, b) in buckets.iter().enumerate() {
            let used = if let Some(rem) = js_number(b.get("remaining_fraction")) {
                ((1.0 - rem) * 100.0).clamp(0.0, 100.0)
            } else if let (Some(rem), Some(lim)) = (js_number(b.get("remaining")), js_number(b.get("limit"))) {
                if lim > 0.0 { ((1.0 - rem / lim) * 100.0).clamp(0.0, 100.0) } else { continue }
            } else {
                continue;
            };
            let span = b.get("window").and_then(Value::as_str).and_then(parse_window_span);
            let id = b
                .get("id")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .unwrap_or_else(|| format!("group{gi}-bucket{bi}"));
            let name = if !label.is_empty() {
                if span.is_some() {
                    Some(label.clone())
                } else {
                    let bname = b.get("name").and_then(Value::as_str).unwrap_or("").trim();
                    Some(if bname.is_empty() { label.clone() } else { format!("{label} · {bname}") })
                }
            } else {
                b.get("name").and_then(Value::as_str).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
            };
            group_wins.push(Win {
                id,
                span,
                name,
                used_percent: Some(used),
                resets_at: parse_date_ms(b.get("reset_time")),
                ..Win::default()
            });
        }
        // Shorter window first (5h before 7d), matching Claude and Codex.
        group_wins.sort_by(|a, b| {
            let ka = a.span.unwrap_or(f64::INFINITY);
            let kb = b.span.unwrap_or(f64::INFINITY);
            ka.total_cmp(&kb)
        });
        windows.extend(group_wins);
    }

    let limit_reached = windows.iter().any(|w| w.used_percent.is_some_and(|u| u >= 100.0));
    Ok(Quota { windows, limit_reached, ..Quota::default() })
}

/// Checks Antigravity quota right now through `agy usage --json`.
fn query_now() -> Res<Quota> {
    let bin = find_agy().ok_or_else(|| qerr("agyNotFound"))?;
    let (code, stdout, stderr) = run_agy(&bin)?;
    parse_usage(&stdout, &stderr, code == Some(0))
}

/// Verifies `agy usage --json` works and builds the [`Saved`] record for the single local Antigravity account.
pub(crate) fn connect() -> Res<Saved> {
    let _ = query_now()?;
    Ok(Saved { svc: "antigravity".into(), email: LOCAL_WHO.into(), access: "cli".into(), ..Saved::default() })
}

pub(crate) fn fetch(id: &str) -> Res<Quota> {
    if store::get(id).is_none() {
        return Err(FetchErr::NotLoggedIn);
    }
    query_now()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &[u8] = br#"{
        "conversation_id": "",
        "status": "SUCCESS",
        "response": "",
        "command": {
            "name": "usage",
            "data": {
                "groups": [
                    {
                        "name": "Gemini Models",
                        "buckets": [
                            {"id": "gemini-weekly", "name": "Weekly Limit Remaining", "window": "weekly", "remaining_fraction": 0.9125, "reset_time": "2026-12-17T06:27:16Z"},
                            {"id": "gemini-5h", "name": "Five Hour Limit Remaining", "window": "5h", "remaining_fraction": 0.68, "reset_time": "2026-12-10T11:27:16Z"}
                        ]
                    },
                    {
                        "name": "Claude and GPT models",
                        "buckets": [
                            {"id": "3p-weekly", "name": "Weekly Limit Remaining", "window": "weekly", "remaining_fraction": 1},
                            {"id": "3p-5h", "name": "Five Hour Limit Remaining", "window": "5h", "remaining_fraction": 1}
                        ]
                    }
                ]
            }
        }
    }"#;

    #[test]
    fn parses_real_usage_json() {
        let q = parse_usage(SAMPLE, b"", true).unwrap();
        assert!(!q.limit_reached);
        assert_eq!(q.windows.len(), 4);
        // 5h comes before weekly within each group.
        assert_eq!(q.windows[0].id, "gemini-5h");
        assert_eq!(q.windows[0].span, Some(5.0 * H));
        assert_eq!(q.windows[0].name.as_deref(), Some("Gemini"));
        assert!((q.windows[0].used_percent.unwrap() - 32.0).abs() < 1e-6);
        assert!(q.windows[0].resets_at.is_some());

        assert_eq!(q.windows[1].id, "gemini-weekly");
        assert_eq!(q.windows[1].span, Some(7.0 * D));
        assert_eq!(q.windows[1].name.as_deref(), Some("Gemini"));
        assert!((q.windows[1].used_percent.unwrap() - 8.75).abs() < 1e-6);

        assert_eq!(q.windows[2].id, "3p-5h");
        assert_eq!(q.windows[2].name.as_deref(), Some("Claude/GPT"));
        assert_eq!(q.windows[2].used_percent, Some(0.0));
        assert_eq!(q.windows[2].resets_at, None);

        assert_eq!(q.windows[3].id, "3p-weekly");
        assert_eq!(q.windows[3].span, Some(7.0 * D));
    }

    #[test]
    fn marks_limit_reached_at_zero_remaining() {
        let body = br#"{"status":"SUCCESS","command":{"name":"usage","data":{"groups":[{"name":"Gemini Models","buckets":[{"id":"gemini-5h","window":"5h","remaining_fraction":0}]}]}}}"#;
        let q = parse_usage(body, b"", true).unwrap();
        assert!(q.limit_reached);
        assert_eq!(q.windows[0].used_percent, Some(100.0));
    }

    #[test]
    fn classifies_known_cli_errors() {
        assert_eq!(parse_usage(b"", b"Error: unknown command \"usage\"", false), Err(qerr("agyUpdate")));
        assert_eq!(
            parse_usage(br#"{"status":"ERROR","response":"The agy usage command isn't available when you sign in with a Gemini API key."}"#, b"", false),
            Err(qerr("agyApiKey"))
        );
        assert_eq!(parse_usage(b"", b"Not signed in. Run agy to sign in.", false), Err(qerr("agyNotLoggedIn")));
        assert_eq!(parse_usage(b"", b"dial tcp: lookup example.com: no such host", false), Err(FetchErr::Offline));
        assert!(matches!(parse_usage(b"", b"HTTP 429 Too Many Requests", false), Err(FetchErr::Quota(q)) if q.code == "rateLimited"));
    }

    #[test]
    fn parses_window_spans_and_group_labels() {
        assert_eq!(parse_window_span("5h"), Some(5.0 * H));
        assert_eq!(parse_window_span("weekly"), Some(7.0 * D));
        assert_eq!(parse_window_span("daily"), Some(D));
        assert_eq!(parse_window_span("24h"), Some(24.0 * H));
        assert_eq!(parse_window_span("30d"), Some(30.0 * D));
        assert_eq!(parse_window_span("custom"), None);
        assert_eq!(group_label("Gemini Models"), "Gemini");
        assert_eq!(group_label("Claude and GPT models"), "Claude/GPT");
        assert_eq!(group_label("Open Source Models"), "Open Source");
    }
}
