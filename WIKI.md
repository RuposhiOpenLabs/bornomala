# Bornomala (বর্ণমালা) — Official GitHub Wiki

> **"Your mother tongue doesn't need a license key."**  
> **No crack. No virus. No invoice.** — 100% Free, Open Source (`GPL-3.0-or-later`), and Offline Bangla Typing Suite for Windows 10/11.

[![Get Bornomala from Microsoft Store](https://get.microsoft.com/images/en-us%20dark.svg)](https://apps.microsoft.com/detail/9mvfpwg3sjfd)

---

## Table of Contents

1. [Overview & Philosophy](#1-overview--philosophy)
2. [Installation & Distribution Channels](#2-installation--distribution-channels)
3. [Typing Modes & Keyboard Layouts](#3-typing-modes--keyboard-layouts)
4. [Shortcuts, Inline Tools & Office Conveniences](#4-shortcuts-inline-tools--office-conveniences)
5. [Document & Text Converter](#5-document--text-converter)
6. [Architecture & Crate Map](#6-architecture--crate-map)
7. [Configuration & Local Storage](#7-configuration--local-storage)
8. [Native Windows TSF COM & Safe Updates](#8-native-windows-tsf-com--safe-updates)
9. [CLI Reference (`bornomala-cli`)](#9-cli-reference-bornomala-cli)
10. [Building from Source & Release Engineering](#10-building-from-source--release-engineering)
11. [Troubleshooting & FAQ](#11-troubleshooting--faq)

---

## 1. Overview & Philosophy

**Bornomala (বর্ণমালা)** is built in pure Rust by **[Ruposhi Open Labs](https://github.com/RuposhiOpenLabs)** (Lead Developer: **[Ryan Shelby](https://github.com/MdSagorMunshi/)**, Support: [ryn@disr.it](mailto:ryn@disr.it)) to replace cracked, malware-laden legacy Bangla typing software with an open-source, auditable, modern typing suite.

- **Zero Telemetry & Zero Keystroke Logging:** All keystroke translation, phonetic ranking, and text conversions execute strictly in local RAM.
- **100% Offline Core:** Neither typing nor document conversion ever makes network requests ([PRIVACY.md](PRIVACY.md)).
- **Dual-Output Compatibility:** Supports modern canonical **Unicode Bangla** (`U+0980..U+09FF`) alongside lossless **Legacy SutonnyMJ ANSI** for court, press, printing, and government workflows.

---

## 2. Installation & Distribution Channels

| Channel | Best For | Auto-Updates | Package |
| --- | --- | --- | --- |
| **Microsoft Store (Official)** | Everyday Windows 10/11 users wanting Store delivery & automatic updates | Managed by Microsoft Store | [apps.microsoft.com/detail/9mvfpwg3sjfd](https://apps.microsoft.com/detail/9mvfpwg3sjfd) |
| **Windows Setup Installer (`.exe`)** | System-wide install (`C:\Program Files\Bornomala`), x64/x86 TSF COM registration, 10 system fonts | Built-in signed GitHub Updater (`Ed25519` + `SHA-256`) | [GitHub Releases](https://github.com/RuposhiOpenLabs/bornomala/releases/latest) (`Bornomala-Setup-v1.2.0.exe`) |
| **Portable Archive (`.zip`)** | USB / zero-installer usage or manual per-user `HKCU` registration | Manual / Download new ZIP | `Bornomala-v1.2.0-portable-windows-x64.zip` |

> [!NOTE]
> When running inside a Microsoft Store MSIX container, `is_msix_packaged()` (`GetCurrentPackageFullName` in `crates/bornomala-app/src/win32/api.rs`) automatically disables external GitHub self-update checks so updates are handled exclusively through the Microsoft Store, and synchronizes **Launch on startup** via the WinRT `Windows.ApplicationModel.StartupTask` API (`BornomalaStartupTask`).

### 10 Preloaded Bangla Fonts
1. `Nikosh.ttf`
2. `NikoshBAN.ttf`
3. `NikoshGrameen.ttf`
4. `NikoshLight.ttf`
5. `NikoshLightBan.ttf`
6. `SutonnyMJ Regular.ttf`
7. `AdorshoLipi_20-07-2007.ttf`
8. `Bangla.ttf`
9. `SumiBrush-Regular.ttf`
10. `SumiBrush-Bold.ttf`

*(In the Microsoft Store build, fonts are bundled inside the app package and can be installed per-user in one click from **Settings → Theme & Fonts → Install/Repair Fonts**.)*

---

## 3. Typing Modes & Keyboard Layouts

Bornomala launches in **English Pass-Through** mode by default (configurable in Settings).

| Mode | Default Hotkey | Output | Notes |
| --- | --- | --- | --- |
| **Phonetic (Avro-compatible)** | `F12` | Unicode Bangla | Live inline composition + anchored candidate box (`1–9` select, `↑/↓/Tab`, `Esc` cancel). Supports `289` Avro 5.6.0 rules, `2,472` autocorrect entries, `159k+` FST lexicon, `737` suffixes, Beyond-Avro aliases (`gyan` → `জ্ঞান`), and **Smart Phonetic Memory v2 (`BORNMEM2`)**. |
| **Classic Fixed Unicode** | `Ctrl + Alt + V` | Unicode Bangla | Pre-base vowel reordering (`ি/ে/ৈ`), split vowel merging (`কে` + `া` → `কো`), retroactive Reph (`কম` + `Shift+A` → `কর্ম`), optional **Atomic Backspace**. |
| **Classic SutonnyMJ ANSI** | `Ctrl + Alt + B` | SutonnyMJ 8-bit | Legacy ANSI encoding for older government forms, CorelDRAW/Illustrator/Photoshop templates, and press workflows. |
| **English (Pass-Through)** | `Ctrl + Alt + E` | English ASCII | Bypasses Bangla composition immediately. |

### Included Unicode Layouts (`data/layouts/`)
Switch layouts or import a custom `.json` layout from **Settings → General**:
- **Classic Fixed Unicode** (`classic_unicode.json`)
- **UniJoy** (`unijoy.json`)
- **National (Jatiya)** (`national_jatiya.json`)
- **Probhat** (`probhat.json`)

### Optional Per-App Auto-Switch (Opt-In, Default OFF)
When enabled in **Settings → General**, Bornomala tracks foreground window changes via event-driven `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` (with UWP `ApplicationFrameHost.exe` child unwrapping) so apps remember their own mode automatically (e.g., Notepad in Phonetic, Word in ANSI, terminal in English). Custom rules follow `process.exe = phonetic | unicode | ansi | english`.

---

## 4. Shortcuts, Inline Tools & Office Conveniences

All hotkeys are customizable in **Settings → Shortcuts & Snippets**:

| Action | Default Shortcut / Trigger | Behavior |
| --- | --- | --- |
| **Toggle Phonetic / English** | `F12` | Switches between Phonetic Bangla and English |
| **Switch Unicode / ANSI / English** | `Ctrl+Alt+V` / `Ctrl+Alt+B` / `Ctrl+Alt+E` | Direct mode switch with brief click-through Mode OSD pill |
| **Open Converter Window** | `Ctrl+Alt+C` | Opens the 3-tab Bornomala Converter |
| **Inline Selection / Word Convert** | `Ctrl+Alt+R` | Converts selected text (or cursor word) between Unicode ⇄ SutonnyMJ ANSI in place |
| **Script-Aware Number to Words (Kothay)** | `Ctrl+Alt+W` | `420` → `Four Hundred Twenty`; `৪২০` → `চারশত বিশ` (plain by default without unwanted currency words; handles decimals nicely) |
| **Inline Banglish → Bangla** | `Ctrl+Alt+P` | Transliterates selected/cursor Banglish words into Unicode Bangla in place |
| **Smart Digit Toggle** | `Ctrl+Alt+D` | Converts numerals between English (`0-9`) and Bangla (`০-৯`) in place |
| **Offline Bangla Spellcheck** | `Ctrl+Alt+S` | Fixes selected misspelled Bangla text in place using the `159k+` FST lexicon & confusion pairs (`শ/ষ/স`, `ি/ী`, `ু/ূ`, `ন/ণ`) |
| **Inline Quick Calculator** | `<expr>=` + `Enter` | Evaluates inline math in English or Bangla digits (e.g. `125*8=` + `Enter` → `1000`, `৪২০+৮০=` + `Enter` → `৫০০`), including NumPad operators |
| **Bangla Date & Snippet Picker** | `Ctrl+;` | Opens searchable popup (`✔ Insert` / `📋 Copy`) for built-in dates & office snippets |

### Built-in Office Snippets (`crates/bornomala-engine/src/conveniences/text_expander.rs`)
- `;date` / `;today` / `;tarikh` → Today's Revised 2019 Bangla calendar date (`১৮ অগ্রহায়ণ, ১৪৩৩ বঙ্গাব্দ`)
- `;edate` → Today's Gregorian date in Bangla numerals
- `;gov` → `গণপ্রজাতন্ত্রী বাংলাদেশ সরকার`
- `;memo` → `স্মারক নং: `
- `;sub` → `বিষয়: `
- `;sal` → `মহোদয়,\nসবিনয় নিবেদন এই যে, `
- `;closing` → `বিনীত নিবেদক,\n`
- `;cc` → `সদয় অবগতি ও প্রয়োজনীয় ব্যবস্থা গ্রহণের জন্য অনুলিপি প্রেরিত হলো:`
- `;sign` → `স্বাক্ষর ও সিল`
- Custom snippets (`;tag = expansion`) can be configured in **Settings**.

---

## 5. Document & Text Converter

Open via **`Ctrl + Alt + C`**, the floating toolbar, or the system tray menu:

1. **Tab 1 — Live Text Converter, Spellchecker & Encoding Doctor:** Bidirectional Unicode ⇄ SutonnyMJ ANSI, Banglish ➔ Bangla, Digit toggle (`0-9` ⇄ `০-৯`), **`🩺 অটো-ডিটেক্ট ও মেরামত`** (auto-repairs SutonnyMJ ANSI, split vowel signs `ো/ৌ/আ`, decomposed nuktas `ড়/ঢ়/য়`, reversed PDF pre-kars `ি/ে/ৈ`, and duplicate hasanta), and **`✓ বানান পরীক্ষা`** (offline spellchecker with 1-click auto-fix), plus **live character, word, sentence, and line counts**.
2. **Tab 2 — Document & Batch Converter:** Converts single `.docx`, `.doc`, `.pdf`, `.txt` files, multiple selected files, or entire folders while preserving original styling, tables, and page layout (`crates/bornomala-engine/src/doc_converter/`).
3. **Tab 3 — Number to Words (কথায় রূপান্তর):** Converts Bangla or English amounts with presets and an optional **Currency (`টাকা ও মাত্র` / `Taka / Paisa`)** toggle.
4. **Interactive Layout Viewer, Juktoborno Finder & Symbol Palette:** Multi-tab visual OSK (`⌨ কীবোর্ড লেআউট`), searchable `70+` conjunct guide with per-layout physical key sequences (`🧩 যুক্তবর্ণ খুঁজুন`), and clickable symbol grid (`🔣 প্রতীক ও চিহ্ন`).

---

## 6. Architecture & Crate Map

```mermaid
graph TD
    subgraph Windows Desktop Integration
        APP["bornomala-app (Win32 GUI, Tray, Toolbar, Hooks, Updater)"]
        TSF["bornomala-tsf (x64 & x86 COM In-Process Text Service + Watchdog)"]
    end

    subgraph Pure Rust Core
        ENG["bornomala-engine (Unicode, ANSI, Doc Converter, Office Tools, AppConfig)"]
        PHO["bornomala-phonetic (Avro Rules, 159k FST Dict, Fuzzy Aliases, BORNMEM2)"]
        UI["bornomala-ui (SVG Theme System, Desi Palettes, BN/EN Localization)"]
        UPD["bornomala-update (GitHub Release Parser, Ed25519 & SHA-256 Verifier)"]
    end

    subgraph Tooling & Verification
        CLI["bornomala-cli (Terminal Converter & Diagnostics)"]
        LAB["bornomala-lab (Interactive TUI Typing Lab)"]
        SPEC["bornomala-spec-tools (Vector Oracle Verifier)"]
    end

    APP --> ENG
    APP --> UI
    APP --> UPD
    TSF --> ENG
    ENG --> PHO
    CLI --> ENG
    CLI --> UI
    LAB --> ENG
    SPEC --> ENG
```

| Crate | Path | Responsibility |
| --- | --- | --- |
| `bornomala-app` | `crates/bornomala-app` | Native Windows GUI (`win32/mod.rs`), floating toolbar, system tray & 25 custom SVG menu icons, low-level hooks (`hook.rs`), Mode OSD, Settings, Converter, Snippet Picker, Layout Viewer, About, Changelog, and Self-Updater (`updater.rs`). |
| `bornomala-engine` | `crates/bornomala-engine` | Platform-independent core: `BornomalaEngine`, layout registry, `BanglaConverter` (+ Encoding Doctor), `juktoborno` catalog/key-finder & symbols, `.docx`/`.doc`/`.pdf`/`.txt` document converter, calculator, number-to-words, 2019 Bangla date, text expander, live text stats, `AppConfig`. |
| `bornomala-phonetic` | `crates/bornomala-phonetic` | Avro 5.6.0 rule evaluator, FST dictionary, offline spellchecker (`spellcheck.rs`), suffix analyzer, autocorrect, fuzzy Beyond-Avro aliases, and encrypted time-decayed context memory (`BORNMEM2`). |
| `bornomala-tsf` | `crates/bornomala-tsf` | Windows TSF COM DLL (`x64` + `x86` WOW64) with `std::panic::catch_unwind` FFI barriers and 5-error Pass-Through watchdog. |
| `bornomala-ui` | `crates/bornomala-ui` | Design tokens, SVG renderer (`Light`, `Dark Emerald`, `High Contrast`), and bilingual localization. |
| `bornomala-update` | `crates/bornomala-update` | GitHub Releases metadata parser, rollback guard, `SHA-256` & `Ed25519` payload signature verification. |
| `bornomala-cli` | `crates/bornomala-cli` | Cross-platform CLI tools (`convert`, `spell`, `repair`, `juk`, `amount`, `date`, `digits`, `type`, `inspect`, `fonts`, `setup`). |
| `bornomala-lab` | `crates/bornomala-lab` | Interactive terminal laboratory for testing layouts side-by-side. |
| `bornomala-spec-tools` | `crates/bornomala-spec-tools` | Ground-truth test vector verification runner (`data/test_vectors/`). |

---

## 7. Configuration & Local Storage

- **Settings file:** `%APPDATA%\Bornomala\settings.json` (`AppConfig::default_path()`)
- **Learned Phonetic Memory:** Stored encrypted inside `%APPDATA%\Bornomala` (`BORNMEM2` binary store); clearable anytime from **Settings → Shortcuts & Snippets → Reset Memory**.
- **Updater Staging Folder (GitHub EXE installs only):** `%LOCALAPPDATA%\Bornomala\updates\` (`bornomala-updater.exe` and temporary downloaded setup executables are swept automatically after restart).
- **Windows Registry Keys (EXE Installer):**
  - `HKLM\Software\Bornomala` (`InstallDir`, `Version`, `Publisher`, `PendingChangelog`)
  - `HKCR\CLSID\{7B8961D0-2A41-4E6A-91D0-006A4E202611}` (x64 & WOW6432Node x86 TSF COM registration)

---

## 8. Native Windows TSF COM & Safe Updates

- **Dual Architecture TSF:** The setup installer deploys and registers both 64-bit `bornomala_tsf.dll` and 32-bit `bornomala_tsf_x86.dll` (`WOW6432Node`) so 32-bit legacy Windows tools and 64-bit modern apps both work seamlessly.
- **Cryptographic Update Verification (`bornomala-update`):** Standalone EXE releases verify `SHA-256` digests and `Ed25519` signatures before launching the elevated `--update-wizard`.
- **Zero-Lock In-Place Upgrades (`v1.1.1+`):**
  - `DownloaderWindow` copies `bornomala.exe` outside `$INSTDIR` (`%LOCALAPPDATA%\Bornomala\updates\bornomala-updater.exe`) prior to UAC elevation so the running updater does not lock `$INSTDIR\bornomala.exe`.
  - In `installer/bornomala_setup.nsi`, `!macro InstallBinarySafe` closes all Bornomala window classes (`BornomalaCoreMsgClass`, `BornomalaToolbarClass`, etc.), renames any host-locked binary (`bornomala.exe` / `bornomala_tsf*.dll`) aside to `*.old.<pid>`, schedules deferred `MoveFileExW` cleanup on reboot, and writes the updated binary cleanly on the first attempt.

---

## 9. CLI Reference (`bornomala-cli`)

```bash
# Convert between Unicode and SutonnyMJ ANSI
cargo run -p bornomala-cli -- convert --to-ansi "আমার সোনার বাংলা"
cargo run -p bornomala-cli -- convert --to-unicode "Avgvi ‡mvbvi evsjv"

# Number to words (plain by default, or --currency)
cargo run -p bornomala-cli -- amount 420
cargo run -p bornomala-cli -- amount --currency 125000.75

# Digit conversion & Revised Bangla Date
cargo run -p bornomala-cli -- digits --to-bangla "2026"
cargo run -p bornomala-cli -- date 2026-12-16

# Offline spellcheck, broken encoding repair, & Juktoborno lookup (v1.2.0+)
cargo run -p bornomala-cli -- spell --fix "আমার সোনার বাংলা পরিক্ষা"
cargo run -p bornomala-cli -- repair "Avgvi †mvbvi evsjv"
cargo run -p bornomala-cli -- juk --layout unijoy "ক্ষ"

# Preloaded fonts & simulated keystrokes
cargo run -p bornomala-cli -- fonts list
cargo run -p bornomala-cli -- type --scheme phonetic "amader bangladesh"
```

---

## 10. Building from Source & Release Engineering

### Run All Tests & Cross-Compile Checks (Linux / Windows)
```bash
# Workspace unit, property, conformance, E2E, TSF host, UI, and updater tests
cargo test --workspace

# Verify ground-truth Unicode, ANSI, Phonetic, and Converter test vectors
cargo run -p bornomala-spec-tools

# Cross-compile Windows targets from Linux (MinGW-w64)
cargo test -p bornomala-app -p bornomala-tsf --target x86_64-pc-windows-gnu --no-run
cargo check -p bornomala-tsf --target i686-pc-windows-gnu
```

### Build Installer, Portable ZIP & Store MSIX
- **Installer + Portable ZIP (Linux with `makensis` + `zip`):**
  ```bash
  ./scripts/package_release.sh
  ```
  Outputs to `target/release-dist/` (`Bornomala-Setup-v<ver>.exe`, `Bornomala-v<ver>-portable-windows-x64.zip`, `SHA256SUMS.txt`).
- **Microsoft Store MSIX (Windows 10/11 SDK `makeappx.exe`):**
  ```powershell
  .\scripts\build_msix.ps1 -IdentityName "<IDENTITY_NAME>" -Publisher "<CN=...>" -PublisherDisplayName "<PUBLISHER>"
  ```
- **Automated CI Release (`.github/workflows/release.yml`):** Pushing tag `v*` compiles all Windows binaries, builds the NSIS setup + portable ZIP, publishes the GitHub Release, and packs the Store `.msix` using repository secrets (`MSSTORE_IDENTITY_NAME`, `MSSTORE_PUBLISHER_ID`, `MSSTORE_PUBLISHER_DISPLAY_NAME`).

---

## 11. Troubleshooting & FAQ

- **ANSI text shows unreadable English characters like `Avgvi evsjv`?**  
  Ensure your document/editor font is set to **`SutonnyMJ`** (or switch Bornomala to **Unicode** via `Ctrl+Alt+V` for browsers/chat/modern apps).
- **Fonts are missing in Microsoft Store install?**  
  Open **Bornomala Settings → থিম ও ফন্ট (Theme & Fonts) → Install/Repair Fonts** to install all 10 bundled fonts into `%LOCALAPPDATA%\Microsoft\Windows\Fonts` immediately.
- **TSF service isn't showing or stopped responding in a host app?**  
  Open **Bornomala Settings → আপডেট ও TSF → TSF COM সার্ভিস রেজিস্টার / মেরামত করুন (`regsvr32`)**.
- **Where are bugs reported?**  
  Open an issue on [GitHub Issues](https://github.com/RuposhiOpenLabs/bornomala/issues) or email [ryn@disr.it](mailto:ryn@disr.it).
