# Microsoft Store & GitHub Release Guide — Bornomala v1.1.0

## 1. What You Must Provide / Do in Microsoft Partner Center

1. **Reserve the App Name:**
   - Sign in to **Microsoft Partner Center** (`partner.microsoft.com/dashboard`).
   - Go to **Apps and games -> New product -> MSIX or PWA**.
   - Reserve **`Bornomala`** (or **`Bornomala (বর্ণমালা)`**).
2. **Copy Your Partner Center Identity Values** (*Product management -> Product identity*):
   - **`Identity Name`** (e.g., `RuposhiOpenLabs.Bornomala` or `<Company>.<App>`)
   - **`Identity Publisher`** (exact `CN=XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX` string assigned by Microsoft Partner Center)
   - **`PublisherDisplayName`** (your verified developer/company name in Partner Center)
3. **Provide those 3 values to build the Store `.msix`:**
   - Either pass them to `scripts/build_msix.ps1` on Windows:
     ```powershell
     .\scripts\build_msix.ps1 `
       -IdentityName "<YOUR_IDENTITY_NAME>" `
       -Publisher "<CN=...>" `
       -PublisherDisplayName "<YOUR_PUBLISHER_DISPLAY_NAME>" `
       -Version "1.1.0.0"
     ```
   - Or save GitHub repository secrets/variables (`MSSTORE_IDENTITY_NAME`, `MSSTORE_PUBLISHER_ID`, `MSSTORE_PUBLISHER_DISPLAY_NAME`) and trigger `.github/workflows/release.yml`!
   - **Important:** Do **not** self-sign or pre-sign the `.msix` uploaded to Partner Center — Microsoft automatically signs the package during certification.
4. *(Optional, for global Windows font auto-registration without clicking Repair Fonts in Settings)*:
   - Open a free support request at `https://aka.ms/storesupport` requesting **`windows.sharedFonts`** permission for your publisher account before uncommenting `<uap4:Extension Category="windows.sharedFonts">` in `msix/AppxManifest.xml.template`.
   - Even without `windows.sharedFonts`, the MSIX package bundles all 10 `.ttf` fonts inside `fonts\` and Bornomala's Settings -> Theme & Fonts tab can install them per-user into `%LOCALAPPDATA%\Microsoft\Windows\Fonts` in one click.

---

## 2. Ready-to-Paste Store Listing Fields

- **Category:** `Utilities & tools`
- **Age Rating:** `3+` / `Everyone` (utility software, zero user-generated content or tracking)
- **Privacy Policy URL:**
  `https://github.com/RuposhiOpenLabs/bornomala/blob/main/PRIVACY.md`
- **Website / Support URL:**
  `https://github.com/RuposhiOpenLabs/bornomala`
- **Support Contact Email:**
  `ryn@disr.it`

### Short Description (English)
100% offline, open-source Bangla typing suite with Avro Phonetic, UniJoy, Probhat, National, Bijoy ANSI/Unicode converter, inline quick calculator, and smart word learning.

### Full Description (English)
Bornomala (বর্ণমালা) is a fast, lightweight, 100% offline, and open-source Bangla typing and text conversion suite built in pure Rust.

Key Features:
• Input Modes: Avro-compatible Phonetic (with smart Beyond-Avro aliases and adaptive local word memory), Classic Unicode (UniJoy, National Jatiya, Probhat, and custom JSON layouts), and SutonnyMJ ANSI.
• Bidirectional Converter: Lossless Unicode ⇄ SutonnyMJ ANSI conversion for plain text and batch .docx / .doc / .pdf / .txt files, plus live word, character, sentence, and line counts.
• Quick Shortcuts Across Windows Apps:
  - F12 / Ctrl+Space: Toggle Phonetic Bangla / English
  - Ctrl+Alt+V / Ctrl+Alt+B / Ctrl+Alt+E: Unicode / ANSI / English
  - Ctrl+Alt+R: Convert selected Unicode ⇄ Bijoy ANSI text in place
  - Ctrl+Alt+W: Convert English or Bangla numbers into words (plain or currency in Converter)
  - Ctrl+Alt+P / Ctrl+Alt+D: Banglish ➔ Bangla & smart digit toggle (0-9 ⇄ ০-৯)
  - Ctrl+;: Bangla Date & Official Snippet picker
• Privacy-First: Zero telemetry, zero keystroke logging, zero accounts, and completely offline.

---

## 3. Ready-to-Paste Certification Notes (`Notes for certification`)

Paste this into the Partner Center submission's **Notes for certification** field to explain `runFullTrust` + global keyboard/mouse hooks:

> Bornomala is an open-source Bangla Input Method Editor (IME) and keyboard layout utility (GPL-3.0, source available at https://github.com/RuposhiOpenLabs/bornomala).
>
> 1. Why `runFullTrust` and `WH_KEYBOARD_LL` / `WH_MOUSE_LL` are required:
>    As a system-wide Bangla keyboard input tool, Bornomala uses Win32 `SetWindowsHookExW(WH_KEYBOARD_LL)` to translate keystrokes into Bengali Unicode/ANSI characters inside third-party editors (such as Notepad, Microsoft Word, browsers, and email clients) and dismisses the non-activating phonetic candidate popup on outside clicks (`WH_MOUSE_LL`).
> 2. Privacy & Offline Guarantee:
>    All keystroke translation and local smart word learning happen strictly offline in volatile local memory (and encrypted local settings in `%APPDATA%\Bornomala`). Bornomala performs zero telemetry, zero keystroke logging, and zero network connections in the Microsoft Store build (GitHub self-updates are automatically disabled when `GetCurrentPackageFullName` detects a Store package).
> 3. How to test:
>    Launch Bornomala -> the top floating toolbar and system tray icon appear -> press F12 (or select "ফোনেটিক / Phonetic" from the bar) -> open Notepad and type `ami banglay likhi` to see live Bangla phonetic conversion and candidate suggestions. Press `F12` or `Ctrl+Alt+E` to switch back to English pass-through.
