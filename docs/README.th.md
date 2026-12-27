<h1 align="center">
  <img src="../build/icon.png" alt="" width="112"><br>
  Ai Quota Overlay
</h1>

<p align="center">
  วงล้อเล็กๆ ลอยบนจอ บอกว่าโควต้า Claude · Codex · Cursor · Copilot · Antigravity เหลือเท่าไหร่ และจะรีเซ็ตเมื่อไหร่
</p>

<p align="center">
  <a href="https://github.com/artmasster/ai_quota_overlay/releases/latest"><img alt="ดาวน์โหลดรุ่นล่าสุด" src="https://img.shields.io/github/v/release/artmasster/ai_quota_overlay?style=for-the-badge&label=Download&color=10a37f"></a>
</p>

<p align="center">
  <img alt="Windows, macOS และ Linux" src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-a5b4fc">
  <img alt="เขียนด้วย Rust" src="https://img.shields.io/badge/Made%20with-Rust-dea584">
  <a href="https://github.com/artmasster/ai_quota_overlay/releases"><img alt="จำนวนดาวน์โหลด" src="https://img.shields.io/github/downloads/artmasster/ai_quota_overlay/total?label=Downloads&color=d97757"></a>
  <a href="../LICENSE"><img alt="สัญญาอนุญาต MIT" src="https://img.shields.io/badge/License-MIT-blue"></a>
</p>

<p align="center">
  <a href="../README.md">English</a> · <b>ไทย</b>
</p>

<p align="center">
  <img src="images/banner.webp" alt="กล่องสีเข้มลอยอยู่ มีวงโควต้าสี่วงพร้อมหน้าตาน่ารัก อยู่เหนือโต๊ะทำงาน" width="900">
</p>

ผู้ช่วยเขียนโค้ดแบ่งโควต้าเป็นรอบ ๆ: 5 ชั่วโมง 7 วัน หรือรอบบิลรายเดือน Ai Quota Overlay วางวงเล็ก ๆ หนึ่งวงต่อรอบไว้บนจอ
เห็นได้ทันทีว่าเหลือเท่าไหร่ และอีกนานแค่ไหนจะได้คืน ไม่ต้องเปิดหน้าเว็บสักหน้า

<table>
  <tr>
    <td align="center" width="33%">
      <img src="images/feature-overlay.webp" alt="" width="140"><br>
      <b>เห็นตลอด</b><br>
      ลอยบนสุดได้ทุกจอ แต่ไม่แย่ง focus
    </td>
    <td align="center" width="33%">
      <img src="images/feature-accounts.webp" alt="" width="140"><br>
      <b>login ในแอปได้เลย</b><br>
      ไม่ต้องลง CLI และเพิ่มได้หลายบัญชีต่อบริการ
    </td>
    <td align="center" width="33%">
      <img src="images/feature-light.webp" alt="" width="140"><br>
      <b>เบามาก</b><br>
      เขียนด้วย Rust: ตัวติดตั้ง ~1.7 MB · 1 process · RAM ~25 MB
    </td>
  </tr>
</table>

<p align="center">
  <img src="vertical.png" alt="กล่องแนวตั้ง เปิดรายละเอียดของ Codex เป็นภาษาไทย" width="440">
</p>

## ดาวน์โหลด

**[ดาวน์โหลดรุ่นล่าสุดจากหน้า Releases](https://github.com/artmasster/ai_quota_overlay/releases/latest)**

| ระบบ | ไฟล์ | อัปเดตในแอป |
|---|---|---|
| 🪟 **Windows 10 / 11** | `AiQuotaOverlay-x.y.z-win-x64-setup.exe` (sign แล้ว ไม่ต้องใช้ admin) | ✅ อัตโนมัติ |
| 🍎 **macOS** Apple Silicon / Intel | `…-mac-arm64.dmg` / `…-mac-x64.dmg` | ↗️ เปิดหน้าดาวน์โหลด |
| 🐧 **Linux** | `…-linux-x86_64.AppImage` / `…-linux-amd64.deb` | ✅ AppImage · ✋ `.deb` ลงทับเอง |

<details>
<summary><b>macOS / Linux เปิดครั้งแรกแล้วโดนเตือน?</b></summary>

- **macOS** (ยังไม่ได้ sign): ลากแอปไปไว้ใน Applications แล้วรัน `xattr -cr "/Applications/Ai Quota Overlay.app"` ครั้งเดียว หรือคลิกขวา → **Open**
- **Linux AppImage**: `chmod +x AiQuotaOverlay-*.AppImage` ก่อน (หน้าต่างโปร่งใสต้องมี compositor · Wayland ใช้ผ่าน XWayland)
</details>

## เริ่มใช้

คลิกขวาที่กล่อง (หรือ `⋯`) เพื่อเปิดหน้าแอป → หมวด **บริการ** → กด **+ Claude** / **+ Codex** / **+ Cursor** / **+ Copilot** / **+ Antigravity**
บริการที่ login ผ่านเบราว์เซอร์กดซ้ำเพื่อเพิ่มบัญชีถัดไปได้เลย ส่วน Antigravity จะดึงผ่าน `agy` CLI บนเครื่องโดยตรง

| บริการ | login ด้วย | นับอะไร |
|---|---|---|
| <img alt="Claude" src="https://img.shields.io/badge/-Claude-d97757?style=flat-square"> | บัญชี claude.ai (Pro / Max / Team) | รอบ 5 ชม. · 7 วัน · Opus · Sonnet |
| <img alt="Codex" src="https://img.shields.io/badge/-Codex-10a37f?style=flat-square"> | บัญชี ChatGPT | รอบ 5 ชม. · 7 วัน · เครดิต |
| <img alt="Cursor" src="https://img.shields.io/badge/-Cursor-a5b4fc?style=flat-square"> | บัญชี Cursor | รอบบิล |
| <img alt="Copilot" src="https://img.shields.io/badge/-Copilot-58a6ff?style=flat-square"> | บัญชี GitHub (แอปคัดลอกโค้ดให้ วางในหน้า GitHub) | premium requests รายเดือน |
| <img alt="Antigravity" src="https://img.shields.io/badge/-Antigravity-22d3ee?style=flat-square"> | `agy` CLI บนเครื่อง (`v1.5.22+` ใช้สิทธิ์ร่วมกับแอป Antigravity) | รอบ 5 ชม. · 7 วัน (Gemini & Claude/GPT) |

> [!NOTE]
> **ข้อจำกัดของ Antigravity:** เพื่อให้ปลอดภัยต่อบัญชีและตรงตามข้อกำหนดของ Google แอปจะดึงโควต้าผ่านคำสั่งทางการ `agy usage --json` แทนการทำ OAuth ตรง
> - ต้องติดตั้ง **Antigravity CLI (`agy` v1.5.22+)** ไว้บนเครื่อง (ถ้ายังไม่มี พอกด **+ Antigravity** แอปจะคัดลอกคำสั่งติดตั้ง 1 บรรทัดให้และเชื่อมให้อัตโนมัติทันทีที่ติดตั้งเสร็จ ไม่ต้องแก้ `PATH`)
> - รองรับ **1 บัญชีบนเครื่องเท่านั้น** (ดึงตามบัญชี Google ที่ login ไว้ใน Antigravity App / CLI ไม่สามารถเพิ่มหลายบัญชีพร้อมกันเหมือนอีก 4 บริการ)
> - ไม่รองรับกรณีใช้ Gemini API key (ต้อง login ด้วยบัญชี Google ใน Antigravity)

<p align="center">
  <img src="settings-th.png" alt="หน้าแอป: บริการ บัญชี และการตั้งค่ากล่อง" width="820">
</p>

## อ่านวงยังไง

- 🟢 **วงละรอบโควต้า** บอก % ที่เหลือ (เขียว > 50% · เหลือง > 20% · แดง) และเวลาก่อนรีเซ็ต `35m` `2h` `4.3d`
- 👆 **คลิกที่วง** ดูรายละเอียด: ใช้ไปเท่าไหร่ รีเซ็ตกี่โมง เครดิตที่เหลือ
- ⏱️ **วงเล็กด้านใน** คือเวลาที่เหลือของรอบ เทียบกับโควต้าที่เหลือ (วงนอก) บอกเลยว่าใช้เร็วไปหรือเหลือเผื่อกี่ %
- ☑️ **เลือกได้** ว่าบัญชีไหน รอบไหน (5 ชม. / 7 วัน / Opus / รอบบิล …) ขึ้นบนกล่อง · ลากเรียงลำดับบัญชีได้
- 🖱️ **วางตรงไหนก็ได้** ทุกจอ · แนวนอน / แนวตั้ง · 3 ขนาด · ปรับความทึบได้
- ⚡ **อัปเดตไวแต่ไม่รัว** เช็คทุก 1 นาที (Claude / Copilot / Antigravity ทุก 5 นาที) โดน 429 ก็ยังโชว์ตัวเลขล่าสุด
- 📶 สถานะอินเทอร์เน็ต *(ไม่บังคับ)* · ⬆️ อัปเดตในแอป · 🌐 English / ไทย

## วิธีใช้

| ทำอะไร | ผล |
|---|---|
| **คลิกที่วง** | ดูรายละเอียด (คลิกด้านนอกเพื่อปิด) |
| **คลิกขวา** ที่กล่อง · `⋯` · ไอคอน tray | เปิดหน้าแอป |
| **ลาก** กล่อง | ย้ายตำแหน่ง (จำไว้ให้) |
| **ดับเบิลคลิก** พื้นที่ว่าง | เช็คทุกบัญชีเดี๋ยวนี้ |
| **ลากการ์ดบัญชี** ในหน้าแอป | เรียงลำดับบนกล่องใหม่ |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Q</kbd> | ซ่อน / แสดงกล่อง |

<table>
  <tr>
    <td align="center"><b>แนวนอน</b><br><img src="hero.png" alt="" width="300"></td>
    <td align="center"><b>หลุดเน็ต</b><br><img src="offline.png" alt="" width="300"><br><br><b>ยังไม่มีบัญชี</b><br><img src="empty.png" alt="" width="90"></td>
  </tr>
  <tr>
    <td align="center"><b>login หมดอายุ</b><br><img src="error.png" alt="" width="300"></td>
    <td align="center"><b>มีอัปเดต</b><br><img src="update.png" alt="" width="300"></td>
  </tr>
</table>

## login แล้วข้อมูลไปไหน

<p align="center">
  <img src="images/how-it-works.th.svg" alt="login ครั้งเดียวในเบราว์เซอร์ Ai Quota Overlay เก็บ token ไว้ในเครื่องนี้ แล้วถามเซิร์ฟเวอร์ของแต่ละเจ้าโดยตรง ไม่มีเซิร์ฟเวอร์กลาง" width="900">
</p>

token เก็บไว้ในเครื่องนี้เท่านั้น (`accounts.json`) และส่งไปแค่เซิร์ฟเวอร์ของเจ้าของบริการนั้นเอง ไม่มีเซิร์ฟเวอร์ของเราคั่นกลาง

> [!NOTE]
> การ login ใช้ช่องทางเดียวกับเครื่องมือของแต่ละเจ้า (Claude Code, Codex CLI, Cursor, Copilot) และตัวเลขมาจาก API ภายในที่ไม่ได้เปิดเป็นทางการ
> ถ้าเจ้าของเปลี่ยนอะไร วงจะขึ้น `!` จนกว่าจะอัปเดตแอป

## แก้ปัญหา

| อาการ | ทำไง |
|---|---|
| วงขึ้น `!` | คลิกที่วงอ่านสาเหตุ · login หมดอายุให้กด **login** ที่บัญชีนั้นในหน้าแอป |
| ขึ้น **รอเช็คใหม่** | เซิร์ฟเวอร์ขอให้รอ (429) ตัวเลขล่าสุดยังอยู่ เดี๋ยวแอปลองใหม่เอง |
| เพิ่มบัญชีที่ 2 แล้วได้บัญชีเดิม | ออกจากระบบในเว็บนั้นก่อน หรือกด **คัดลอกลิงก์** ไปเปิดในหน้าต่างส่วนตัว |
| login Codex: พอร์ต 1455 ถูกใช้อยู่ | ปิด `codex login` ที่ค้างอยู่ก่อน |
| หากล่องไม่เจอ | <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Q</kbd> หรือหน้าแอป → **กลับไปมุมจอ** |
| ไม่ขึ้นทับเกม | ใช้โหมด Borderless / Windowed (Exclusive fullscreen ไม่มี overlay ไหนขึ้นได้) |

ถอนการติดตั้ง: Windows → **Settings → Apps** · macOS ลบแอป · Linux ลบ AppImage หรือ `sudo apt remove ai-quota-overlay`
ข้อมูลอยู่ที่ `%APPDATA%\Ai Quota Overlay` · `~/Library/Application Support/Ai Quota Overlay` · `~/.config/Ai Quota Overlay`

## มีอะไรใหม่

**2.2.2**
- เมื่อล็อกอินสำเร็จ แอปจะเช็กโควตาของบัญชีนั้นทันทีและซ่อนข้อความ “login หมดอายุ” ระหว่างรอผล ถ้าแอปกำลังเช็กโควตาอยู่ จะเช็กบัญชีนี้ซ้ำทันทีที่รอบเดิมจบ

**2.2.0**
- เพิ่ม **Google Antigravity** (ดึงผ่าน `agy` CLI ทางการ `v1.5.22+` บนเครื่อง — รองรับ 1 บัญชีตาม Antigravity App/CLI; ถ้ายังไม่มี `agy` แอปคัดลอกคำสั่งติดตั้งให้และเชื่อมให้อัตโนมัติทันทีที่ติดตั้งเสร็จ)

**2.1.2**
- แก้แถวรีเซ็ตในหน้ารายละเอียดที่ตัวหนังสือซ้อนกันเมื่อข้อความยาว

**2.1.1**
- หน้ารายละเอียดมี **วงเล็กด้านใน** บอกเวลาที่เหลือจนถึงรีเซ็ต เทียบกับโควต้าที่เหลือได้ทันทีว่า "เร็วไป" หรือ "เหลือเผื่อ" กี่ %

**2.1.0**
- **login ในแอปได้เลย** ไม่ต้องลง CLI · **หลายบัญชีต่อบริการ** ชื่อบัญชีกำกับใต้ชื่อบริการ · ลากเรียงลำดับได้
- เพิ่ม **GitHub Copilot**
- ไม่อ่าน login ของ Claude Code / Codex CLI / แอป Cursor ในเครื่องแล้ว: **อัปเดตแล้ว login ในแอปใหม่ครั้งเดียว**
- Claude / Copilot เช็คทุก 5 นาที ไม่โดน 429 ถี่ๆ · โดนแล้วขึ้น **รอเช็คใหม่** แทน "ผิดพลาด"
- แก้กรอบขาวที่แวบขึ้นบนกล่องทุกนาที · สวิตช์ไม่เด้งกลับตอนปิด · แท็บเลือกเลื่อนนุ่ม

**2.0.x** เขียนใหม่ด้วย Rust (เล็กลงจาก 94 MB เหลือ 1.5 MB) · 3 ขนาดกล่อง · เก็บตัวเลขล่าสุดไว้ตอนเช็คไม่ผ่าน · หน้าแอป 16:9 ลื่นขึ้น

ทุกเวอร์ชัน: [Releases](https://github.com/artmasster/ai_quota_overlay/releases)

<details>
<summary><b>พัฒนา</b></summary>

ต้องมีแค่ [Rust](https://rustup.rs) (Windows: MSVC หรือ `stable-x86_64-pc-windows-gnu` + [WinLibs](https://winlibs.com) · macOS: Xcode CLT · Linux: `build-essential`)

```bash
git clone https://github.com/artmasster/ai_quota_overlay.git && cd ai_quota_overlay
cargo run
```

คำสั่งและตัวแปรช่วยพัฒนา โครงสร้างโค้ด และขั้นตอนออก release อยู่ในหัวข้อ Development ของ [README ภาษาอังกฤษ](../README.md)
</details>

## License

[MIT](../LICENSE) © artmasster · Ai Quota Overlay เป็นโปรเจกต์อิสระ ไม่ได้เกี่ยวข้องหรือได้รับการรับรองจาก Anthropic, OpenAI, Anysphere หรือ GitHub
