<h1 align="center">
  <img src="build/icon.png" alt="" width="112"><br>
  Ai Quota Overlay
</h1>

<p align="center">
  Tiny always-on-top rings that show how much of your Claude, Codex, Cursor, Copilot and Antigravity quota is left, and when it resets.
</p>

<p align="center">
  <a href="https://github.com/artmasster/ai_quota_overlay/releases/latest"><img alt="Download the latest release" src="https://img.shields.io/github/v/release/artmasster/ai_quota_overlay?style=for-the-badge&label=Download&color=10a37f"></a>
</p>

<p align="center">
  <img alt="Windows, macOS and Linux" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-a5b4fc">
  <img alt="Made with Rust" src="https://img.shields.io/badge/Made%20with-Rust-dea584">
  <a href="https://github.com/artmasster/ai_quota_overlay/releases"><img alt="Total downloads" src="https://img.shields.io/github/downloads/artmasster/ai_quota_overlay/total?label=Downloads&color=d97757"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/License-MIT-blue"></a>
</p>

<p align="center">
  <b>English</b> · <a href="docs/README.th.md">ไทย</a>
</p>

<p align="center">
  <img src="docs/images/banner.webp" alt="A small dark floating panel with four quota rings, each with a little face, above a cozy desk" width="900">
</p>

Coding assistants share out their usage in windows: five hours, seven days, a billing month. Ai Quota Overlay keeps one small
ring per window on your screen, so you can see how much is left and how long until it fills up again without opening a single web page.

<table>
  <tr>
    <td align="center" width="33%">
      <img src="docs/images/feature-overlay.webp" alt="" width="140"><br>
      <b>Always in sight</b><br>
      Floats above other windows on any monitor, without stealing focus.
    </td>
    <td align="center" width="33%">
      <img src="docs/images/feature-accounts.webp" alt="" width="140"><br>
      <b>Sign in inside the app</b><br>
      No CLI needed, and several accounts per service.
    </td>
    <td align="center" width="33%">
      <img src="docs/images/feature-light.webp" alt="" width="140"><br>
      <b>Very light</b><br>
      Written in Rust: a ~1.7 MB installer, one process, ~25 MB of RAM.
    </td>
  </tr>
</table>

<p align="center">
  <img src="docs/hero.png" alt="Two Claude accounts, Codex, Cursor and Copilot on the overlay, with one account's detail open" width="560">
</p>

## Download

**[Download the latest version from the Releases page](https://github.com/artmasster/ai_quota_overlay/releases/latest)**

| System | File | Updates inside the app |
|---|---|---|
| 🪟 **Windows 10 / 11** | `AiQuotaOverlay-x.y.z-win-x64-setup.exe` (signed, no admin needed) | ✅ Automatic |
| 🍎 **macOS** Apple Silicon / Intel | `…-mac-arm64.dmg` / `…-mac-x64.dmg` | ↗️ Opens the download page |
| 🐧 **Linux** | `…-linux-x86_64.AppImage` / `…-linux-amd64.deb` | ✅ AppImage · ✋ install the `.deb` over the old one |

<details>
<summary><b>A warning on first start on macOS or Linux?</b></summary>

- **macOS** (not signed yet): drag the app into Applications, then run `xattr -cr "/Applications/Ai Quota Overlay.app"` once, or right-click the app → **Open**
- **Linux AppImage**: run `chmod +x AiQuotaOverlay-*.AppImage` first. Transparent windows need a compositor; on Wayland it runs through XWayland
</details>

## Get started

Right-click the overlay (or click `⋯`) to open the app window → **Services** → press **+ Claude**, **+ Codex**, **+ Cursor**, **+ Copilot** or **+ Antigravity**.
For browser-signed services, finish signing in in your browser (press the same button again to add another account). For Antigravity, the app reads your local `agy` CLI directly.

| Service | Sign in with | What it counts |
|---|---|---|
| <img alt="Claude" src="https://img.shields.io/badge/-Claude-d97757?style=flat-square"> | A claude.ai account (Pro / Max / Team) | 5-hour · 7-day · Opus · Sonnet windows |
| <img alt="Codex" src="https://img.shields.io/badge/-Codex-10a37f?style=flat-square"> | A ChatGPT account | 5-hour · 7-day windows · credits |
| <img alt="Cursor" src="https://img.shields.io/badge/-Cursor-a5b4fc?style=flat-square"> | A Cursor account | The billing period |
| <img alt="Copilot" src="https://img.shields.io/badge/-Copilot-58a6ff?style=flat-square"> | A GitHub account (the app copies the code for you; paste it on GitHub's page) | Monthly premium requests |
| <img alt="Antigravity" src="https://img.shields.io/badge/-Antigravity-22d3ee?style=flat-square"> | Local `agy` CLI (`v1.5.22+`, shares Antigravity App sign-in) | Gemini & Claude/GPT 5-hour · 7-day windows |

> [!NOTE]
> **Antigravity limitations:** To stay within Google's official terms and avoid account suspension risks, Antigravity quota is read via the official `agy usage --json` CLI command instead of direct OAuth.
> - Requires **Antigravity CLI (`agy` v1.5.22+)** on this computer (clicking **+ Antigravity** copies the one-line install command and connects automatically once installed — no `PATH` restart needed).
> - Tracks **1 local account only** (follows whichever Google account is signed in to Antigravity App / CLI; multiple accounts per service are not supported for Antigravity).
> - Not available when signed in with a Gemini API key (Google account sign-in required).

<p align="center">
  <img src="docs/settings-en.png" alt="The app window: services, accounts and overlay settings" width="820">
</p>

## Reading the rings

- 🟢 **One ring per window** shows the percentage left: green above 50%, yellow above 20%, red below that. Under it is the time until it resets: `35m` `2h` `4.3d`
- 👆 **Click a ring** for the details: how much is used, when it resets, credits left
- ⏱️ **The small inner ring** in the details is the time left in the window. Put it next to the quota left (the outer ring) and you can see at once whether you are using it too fast, or how much you have to spare
- ☑️ **Choose** which accounts and which windows (5 hours / 7 days / Opus / billing period …) appear on the overlay · drag accounts to reorder them
- 🖱️ **Put it anywhere**, on any monitor · horizontal or vertical · 3 sizes · adjustable opacity
- ⚡ **Fresh but polite**: checks every minute (Claude, Copilot and Antigravity every 5 minutes). When a service says "too many requests", the last numbers stay up
- 📶 Internet status *(optional)* · ⬆️ updates inside the app · 🌐 English / ไทย

## How to use it

| Do this | Result |
|---|---|
| **Click a ring** | Shows the details (click outside to close) |
| **Right-click** the overlay · `⋯` · the tray icon | Opens the app window |
| **Drag** the overlay | Moves it (the place is remembered) |
| **Double-click** an empty spot | Checks every account right now |
| **Drag an account card** in the app window | Changes the order on the overlay |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Q</kbd> | Hides / shows the overlay |

<table>
  <tr>
    <td align="center"><b>Vertical</b><br><img src="docs/vertical.png" alt="" width="300"></td>
    <td align="center"><b>Offline</b><br><img src="docs/offline.png" alt="" width="300"><br><br><b>No account yet</b><br><img src="docs/empty.png" alt="" width="90"></td>
  </tr>
  <tr>
    <td align="center"><b>Sign-in expired</b><br><img src="docs/error.png" alt="" width="300"></td>
    <td align="center"><b>Update available</b><br><img src="docs/update.png" alt="" width="300"></td>
  </tr>
</table>

## Where your sign-in goes

<p align="center">
  <img src="docs/images/how-it-works.svg" alt="You sign in once in the browser; Ai Quota Overlay keeps the tokens on this computer and asks each provider's own servers directly, with no server in between" width="900">
</p>

Tokens are kept on this computer only (`accounts.json`) and are sent only to the servers of the service they belong to. There is no server of ours in between.

> [!NOTE]
> Signing in uses the same route as each provider's own tools (Claude Code, Codex CLI, Cursor, Copilot), and the numbers come from
> internal APIs that are not officially published. If a provider changes something, the ring shows `!` until the app is updated.

## Troubleshooting

| Problem | What to do |
|---|---|
| A ring shows `!` | Click it to read why · if the sign-in expired, press **Sign in** on that account in the app window |
| It says **Waiting to check again** | The service asked us to wait (429). The last numbers stay up and the app tries again by itself |
| Adding a second account gave the first one again | Sign out on that website first, or press **Copy link** and open it in a private window |
| Codex sign-in: port 1455 is in use | Close any `codex login` that is still running |
| The overlay is lost | <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Q</kbd>, or in the app window → **Snap to corner** |
| It does not show over a game | Use Borderless or Windowed mode (no overlay can appear over exclusive fullscreen) |

Uninstall: Windows → **Settings → Apps** · macOS: delete the app · Linux: delete the AppImage or `sudo apt remove ai-quota-overlay`
Data lives in `%APPDATA%\Ai Quota Overlay` · `~/Library/Application Support/Ai Quota Overlay` · `~/.config/Ai Quota Overlay`

## What's new

**2.2.2**
- The app checks your quota as soon as you sign in again. The expired sign-in message clears while the check runs, even if a previous check is still finishing.

**2.2.0**
- Added **Google Antigravity** (via the official local `agy` CLI `v1.5.22+` — 1 local account, shares sign-in with Antigravity App; auto-copies the install command and connects automatically once installed)

**2.1.2**
- Fixed the reset row in the details running its two sides together when the text is long

**2.1.1**
- The details have a **small inner ring** for the time left until the reset, so you can see at once whether you are using it "too fast" or how much you have to spare

**2.1.0**
- **Sign in inside the app**, no CLI needed · **several accounts per service**, named under the service · drag to reorder
- Added **GitHub Copilot**
- Sign-ins from Claude Code / Codex CLI / the Cursor app on this computer are no longer read: **after updating, sign in once again inside the app**
- Claude and Copilot are checked every 5 minutes so they do not hit 429 so often · when they do, the ring says **Waiting to check again** instead of "error"
- Fixed a white frame that flashed on the overlay every minute · switches no longer bounce back when turned off · the tab pill slides smoothly

**2.0.x** Rewritten in Rust (from 94 MB down to 1.5 MB) · 3 overlay sizes · keeps the last numbers while checks fail · a smoother 16:9 app window

Every version: [Releases](https://github.com/artmasster/ai_quota_overlay/releases)

<details>
<summary><b>Development</b></summary>

All you need is [Rust](https://rustup.rs) (Windows: MSVC, or `stable-x86_64-pc-windows-gnu` + [WinLibs](https://winlibs.com) · macOS: Xcode CLT · Linux: `build-essential`).

```bash
git clone https://github.com/artmasster/ai_quota_overlay.git && cd ai_quota_overlay
cargo run
```

| Command / variable | What it does |
|---|---|
| `cargo test` | Tests (no network, no real sign-ins) |
| `cargo run -- --screenshots docs` | Retakes the README screenshots from demo data (`AQO_SHOT_EXTRA=1` adds every state and animation timings) |
| `python docs/images/make-diagram.py` | Redraws the "where your sign-in goes" diagram in every README language |
| `QUOTA_OVERLAY_DATA_DIR=<folder>` | Keeps settings and accounts somewhere else, away from the real ones |
| `QUOTA_OVERLAY_LOG_REQUESTS=<file>` · `QUOTA_OVERLAY_LOG_FRAMES=<file>` | Logs the URLs called (no tokens) · the time each frame took to draw |
| `QUOTA_OVERLAY_FAKE_429=claude:90` · `QUOTA_OVERLAY_FAKE_UPDATE=9.9.0` | Fakes a 429 · fakes an available update |

Code: [`src/app.rs`](src/app.rs) check timing, placement, animation · [`src/quota/`](src/quota) fetching quotas + sign-in (`login.rs`) + accounts (`store.rs`) · [`src/ui/`](src/ui) drawn by hand with tiny-skia + cosmic-text · [`src/platform/`](src/platform) Win32 / winit

**Releasing:** change `version` in `Cargo.toml` → push the tag `v<version>` (Actions makes a draft with macOS / Linux) → `pwsh scripts/release-windows.ps1 -Publish` (signs the Windows build on the Siam machine and publishes)
</details>

## License

[MIT](LICENSE) © artmasster. Ai Quota Overlay is an independent project and is not affiliated with or endorsed by Anthropic, OpenAI, Anysphere or GitHub.
