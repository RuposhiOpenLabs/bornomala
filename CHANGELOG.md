# Changelog

All notable changes to **Bornomala (বর্ণমালা)** are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [1.2.0] - 2026-12-16

### Release v1.2.0 — Offline Spellchecker, Unicode Doctor, Juktoborno Finder & MS Store Startup Fix

#### Added
* **Offline Bangla Spellchecker & Word Fixer (`bornomala-phonetic`, `Ctrl+Alt+S`):** Embedded 159k+ FST dictionary spellchecker handling Bengali orthographic confusion groups (`শ/ষ/স`, `ি/ী`, `ু/ূ`, `ন/ণ`, `ব/ভ`, etc.), inflectional suffixes with sandhi rejoining, Converter Tab 1 `✓ বানান পরীক্ষা` checker + 1-click auto-fix, customizable global inline hotkey (`Ctrl+Alt+S`), and `bornomala-cli spell`.
* **Unicode Mojibake & Broken Encoding Doctor (`bornomala-engine`):** Automatic source detection & repair (`🩺 অটো-ডিটেক্ট ও মেরামত` in Converter Tab 1 & `bornomala-cli repair`) fixing legacy SutonnyMJ ANSI, split dependent vowels (`ে+া ➔ ো`, `ে+ৗ ➔ ৌ`, `অ+া ➔ আ`), decomposed nuktas (`ড+় ➔ ড়`, `ঢ+় ➔ ঢ়`, `য+় ➔ য়`), visually reversed PDF pre-base kars (`ি/ে/ৈ` before consonant clusters), and duplicate hasanta/ZWJ sequences.
* **Juktoborno Key-Finder & Symbol Palette (`LayoutViewerWindow`, `bornomala-cli juk`):** Upgraded Layout Viewer with `🧩 যুক্তবর্ণ খুঁজুন` (70+ conjuncts, component breakdown, phonetic hints, dynamic key sequences for UniJoy/Probhat/National, insert/copy) and `🔣 প্রতীক ও চিহ্ন` (Bangla/Currency, Typography, Math symbol tiles), plus Tray/Toolbar Tools menu shortcut.
* **Live Release Notes in Update Prompt (`updater.rs` & `changelog.rs`):** Expanded `UpdatePromptWindow` with a scrollable release-notes preview & file-size badge before downloading, and updated `ChangelogWindow` with v1.2.0 highlights.

#### Fixed
* **Microsoft Store (MSIX) Auto-Startup:** Changed `BornomalaStartupTask` from `Enabled="false"` to `Enabled="true"` in `msix/AppxManifest.xml.template` and implemented dependency-free WinRT `Windows.ApplicationModel.StartupTask` COM interop (`RoGetActivationFactory`, `IStartupTaskStatics::GetAsync`, `RequestEnableAsync`, `Disable`, `State`) in `win32/api.rs`, `win32/mod.rs`, and `win32/settings.rs` so Store installs automatically start at login, sync live state in Settings, and offer direct access to Windows Startup Settings if `DisabledByUser`.

---

## [1.1.1] - 2026-12-02

### Release v1.1.1 — Self-Updater Fix, Download Size Progress & Dialog Button Polish

#### Fixed
* **Reliable In-Place Self-Updater (`v1.0.1+ → v1.1.1`):** Resolved an issue where silent `/S` upgrades updated Windows Add/Remove Programs (`DisplayVersion`) while leaving `bornomala.exe` / `bornomala_tsf*.dll` unreplaced when locked by the running updater wizard or Explorer. Fixed the main window class lookup (`BornomalaCoreMsgClass`), staged `--update-wizard` from `%LOCALAPPDATA%\Bornomala\updates\bornomala-updater.exe`, and added safe NTFS rename-aside + deferred `MoveFileExW` cleanup (`InstallBinarySafe`) in `bornomala_setup.nsi`.
* **Live Downloader Total Size & Progress:** Corrected WinINet `HTTP_QUERY_CONTENT_LENGTH` (`5`), seeded total size from GitHub Release asset metadata (`candidate.asset_size`), and switched transfer progress to byte precision so MB/KB size and percentages render immediately instead of `0.0 MB`.
* **Dialog & Button Text Overflow Polish:** Widened prompt, downloader, update wizard, settings (Check Now / Changelog / TSF regsvr32 / footer), about, changelog, layout viewer, converter, and snippet picker buttons and windows so bilingual Bangla/English labels fit cleanly within button borders.

---

## [1.1.0] - 2026-12-02

### Release v1.1.0 — TSF, Layouts, Smart Memory v2, Quick Calculator & Per-App Fix

#### Added
* **Microsoft Store MSIX & Store-Runtime Support:** Added dynamic MSIX package detection (`is_msix_packaged`), disabled external GitHub self-updater inside Store builds, generated Store logo assets (`msix/Assets/`), manifest template (`msix/AppxManifest.xml.template`), Packaging script (`scripts/build_msix.ps1`), release workflow (`.github/workflows/release.yml`), and bilingual `PRIVACY.md`.
* **Additional Keyboard Layouts & Custom Importer:** Added `UniJoy`, `National (Jatiya)`, and `Probhat` layouts alongside `Classic Unicode` and `SutonnyMJ ANSI`, plus Settings `.json` custom layout import.
* **Inline Quick Calculator (`<expr>= + Enter`):** Evaluate English or Bangla math expressions inline across apps (e.g. `125*8= + Enter` ➔ `1000`, `৪২০+৮০= + Enter` ➔ `৫০০`) with NumPad support.
* **Smart Phonetic Word Learning v2 (`BORNMEM2`):** Time-decayed frequency + recency ranking, `(prev_word, roman)` bigram context learning, Backspace self-correction signals, fuzzy stem matching, encrypted persistence, and Settings reset button.
* **Script-Aware Plain Kothay (`Ctrl+Alt+W`) & Quick Transform Hotkeys:** English digits (`420`) ➔ `"Four Hundred Twenty"` and Bangla digits (`৪২০`) ➔ `"চারশত বিশ"` (joined `শত`, optional currency checkbox in Converter); plus configurable Banglish ➔ Bangla (`Ctrl+Alt+P`) and smart digit toggle `0-9` ⇄ `০-৯` (`Ctrl+Alt+D`).
* **Mode-Switch OSD Toast & Converter Live Stats:** Click-through non-activating mode-switch pill OSD (`show_mode_switch_osd`), live word/char/sentence/line counters in Converter, and 25 logo-themed SVG icons across collapsible tray/toolbar menus.
* **Snippet & Bangla Date Picker (`Ctrl+;`), Dark / High-Contrast Themes, Batch Document Converter, & Native Windows TSF COM (`x64`/`x86`):** Full `bornomala_tsf.dll` WOW6432Node registration, one-time post-update changelog dialog, and custom Win10/11 title bar chrome.

#### Fixed
* **Per-App Auto-Mode Switch Deadlock & Lag:** Eliminated self-deadlock on `GLOBAL_ENGINE` mutex and 250ms `LoadLibraryW("kernel32.dll")` polling leak on the hook thread; replaced with event-driven `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)`, UWP `ApplicationFrameHost.exe` unwrapping, per-app session retention, and TSF host-process alignment.
* **Inline Shortcut Simplification:** Removed `=== + Enter` inline Kothay macro in favor of `Ctrl+Alt+W` while keeping inline `<expr>= + Enter` calculator active.

---

## [1.0.1] - 2026-11-24

### Release v1.0.1 (Production Release)

#### Fixed
* **Phonetic Memory Isolation in Automated Tests:** Isolated phonetic candidate memory during automated test runs (`cargo test`) to eliminate cross-test state leakage, preventing property test commits from polluting sequential composition test assertions.
* **Installer Font Conflict Resolution & Rendering:** Added bulk font conflict policy options ("Install All / Replace All" and "Skip All Existing Fonts") to NSIS setup wizard and resolved installation directory path label rendering.
* **Dependency Cleanups:** Removed unused dependencies from `bornomala-app` and `bornomala-phonetic` manifests, eliminating build warnings.

#### Added
* **SumiBrush Calligraphic Fonts:** Added artistic calligraphy fonts (`SumiBrush-Regular.ttf` and `SumiBrush-Bold.ttf`) by Ryan Shelby into the preloaded font catalog (10 fonts total).
* **GitHub Community Templates:** Added bilingual Issue Templates (`bug_report.md`, `feature_request.md`), Issue configuration (`config.yml`), and Pull Request Template (`pull_request_template.md`).

---

## [0.1.0] - 2026-11-03

### Initial Release (Linux-Direct Verified Edition)

#### Added
* **Pure Rust Core Engine (`bornomala-engine`):**
  * Classic Fixed Layout (Unicode Output) with visual pre-base vowel reordering (`ি`, `ে`, `ৈ`), split vowels (`ো`, `ৌ`), Reph (`র্`), hasanta conjunct formation, and selectable atomic/component backspace.
  * Classic Fixed Layout (Legacy ANSI Output) producing 8-bit glyph sequences for SutonnyMJ legacy fonts (431 Juk rules).
  * Avro-Compatible Phonetic Engine with 289 contextual rule conditions, longest-prefix matching, and local learning dictionary.
  * Bidirectional Lossless Converter (`Unicode <-> SutonnyMJ ANSI`).
  * Office Conveniences:
    * Amount in words (Bangla and English Taka & Paisa).
    * Revised Bangla Calendar helper (Bangladesh 2019 Cabinet Revision).
    * Instant numeral converter (English `0-9` ⇄ Bangla `০-৯`).
    * Official text expander for memo headers, government stamps, and signatures.
    * Per-application input scheme memory.
* **Windows Text Services Framework (TSF) COM Server (`bornomala-tsf`):**
  * In-process COM DLL (`x86_64-pc-windows-gnu`, `i686-pc-windows-gnu`, `aarch64-pc-windows-gnullvm`).
  * Panic catch barrier ensuring zero crashes cross into host applications.
  * Circuit-breaker watchdog automatically failing safe into pass-through on 5 consecutive faults.
  * Simulated Host Adapter for automated Linux integration tests.
* **User Interface & Theme System (`bornomala-ui`):**
  * Design system honoring Bangladesh flag green (`#006A4E`), flag red (`#F42A41`), and accessible dark red (`#C21F35`).
  * 4 Themes: Light, Dark, High-Contrast (Accessibility), and Large-Text.
  * 100% Bilingual localization in Bangla and English.
  * High-resolution vector SVG mockups for Floating Bar, On-Screen Keyboard, Converter, Settings, Welcome, and About dialogs.
* **Cryptographic Update & Integrity System (`bornomala-update`):**
  * Ed25519 signature verification and SHA-256 payload hashing.
  * Monotonic rollback protection (`v_remote > v_installed`).
  * Anti-tamper pre-update self-check.
* **Terminal Utilities:**
  * `bornomala-cli`: Terminal CLI tool for text conversion, amount translation, calendar calculation, and typing inspection.
  * `bornomala-lab`: Interactive full-screen terminal typing lab.
  * `bornomala-spec-tools`: Automated specification and ground-truth vector validation suite.
* **Documentation & Registration Scripts:**
  * `scripts/register_user.bat` (per-user non-admin registration).
  * `scripts/register_admin.bat` (system-wide administrator registration).
  * `scripts/unregister.bat` (clean COM uninstallation).
  * `SPECIFICATION.md`: Comprehensive reverse engineering evidence register with confidence levels (Level A, B, C).
  * `DECISIONS.md`: Formal architectural decision log.
  * `WINDOWS_VERIFICATION.md`: Verification register for physical Windows hardware testing.
