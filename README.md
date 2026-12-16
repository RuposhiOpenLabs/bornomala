# Bornomala (বর্ণমালা)

<div align="center">

![License](https://img.shields.io/badge/license-GPL--3.0-blue.svg)
![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20%7C%20Linux-green.svg)
![Offline](https://img.shields.io/badge/privacy-100%25%20Offline-brightgreen.svg)
![Language](https://img.shields.io/badge/rust-2021-orange.svg)
![Security](https://img.shields.io/badge/signing-Ed25519%20Verified-blueviolet.svg)

**Your mother tongue doesn’t need a license key.**  
*আপনার মাতৃভাষার জন্য কোনো লাইসেন্স কি-র প্রয়োজন নেই।*

**No crack. No virus. No invoice.**  
*কোনো ক্র্যাক নেই। কোনো ভাইরাস নেই। কোনো ইনভয়েস নেই।*

<p>
  <a href="https://apps.microsoft.com/detail/9mvfpwg3sjfd">
    <img src="https://get.microsoft.com/images/en-us%20dark.svg" width="200" alt="Get Bornomala from Microsoft Store" />
  </a>
</p>

**[Get from Microsoft Store](https://apps.microsoft.com/detail/9mvfpwg3sjfd)** &nbsp;|&nbsp; **[GitHub Releases](https://github.com/RuposhiOpenLabs/bornomala/releases/latest)**

[English](#english) | [বাংলা](#বাংলা) | [Wiki](WIKI.md) | [Architecture](ARCHITECTURE.md) | [User Manual](MANUAL.md) | [Privacy Policy](PRIVACY.md) | [Security](SECURITY.md)

**Publisher:** [Ruposhi Open Labs](https://github.com/RuposhiOpenLabs) &nbsp;|&nbsp; **Developer:** [Ryan Shelby](https://github.com/MdSagorMunshi/) &nbsp;|&nbsp; **Support:** [ryn@disr.it](mailto:ryn@disr.it)

</div>

---

<a name="english"></a>
## English

Bornomala is a clean, modern, signed, and completely free Bangla typing suite and input method written from scratch in pure Rust. It was created by **[Ruposhi Open Labs](https://github.com/RuposhiOpenLabs)** (developed by **[Ryan Shelby](https://github.com/MdSagorMunshi/)**) to free millions of users in Bangladesh—from government clerks and court stenographers to journalists, teachers, and students—from dependence on cracked, malware-ridden legacy software.

### Why Bornomala?
* **Classic Fixed Layouts & Custom JSON Importer:** Supports classic Bijoy-style Unicode (`Ctrl+Alt+V`), **UniJoy**, **National (Jatiya)**, **Probhat**, and custom imported `.json` layouts (`data/layouts/`), producing canonical Unicode Bangla (`U+0980..U+09FF`).
* **Classic Fixed Layout (Legacy ANSI Output):** Produces legacy SutonnyMJ glyphs (`Ctrl+Alt+B`) for compatibility with existing government forms, land registry documents, and publishing workflows without needing cracked software.
* **Avro-Compatible Phonetic Typing:** Full Banglish-to-Bangla phonetic transliteration (`Ctrl+Space` or `F12`) with 100% Avro 5.6.0 compatibility (`289` rules, `2,472` autocorrect entries from `autodict.dct`, `159k+` word dictionary FST, and `737` morphological suffixes). Features **live inline composition** and an **anchored floating candidate window** following the caret in real time, plus **beyond-Avro** innovations (context-aware n-gram reranking, custom abbreviations, sub-millisecond search, and locally encrypted `BORNMEM2` learning memory).
* **Offline Bangla Spellchecker, Encoding Doctor & Juktoborno Finder (`v1.2.0`):**
  * **Offline Spellchecker:** Check spelling inside Converter (`✓ বানান পরীক্ষা`) or fix selected Bangla text in any app (`Ctrl+Alt+S`) with confusion-pair (`শ/ষ/স`, `ি/ী`, `ু/ূ`, `ন/ণ`) and suffix awareness.
  * **Unicode Mojibake & Encoding Doctor:** One-click auto-detection & repair (`🩺 অটো-ডিটেক্ট ও মেরামত`) for SutonnyMJ ANSI, split vowel signs (`ে+া → ো`), decomposed nuktas (`ড়/ঢ়/য়`), and visually reversed PDF pre-kars.
  * **Interactive OSK, Juktoborno Finder & Symbol Palette:** Visual keyboard layout viewer plus searchable `70+` conjunct guide (showing physical keys per layout) and clickable Bangla/Currency/Math symbol palette.
* **Lossless Universal Document & Text Converter:** High-fidelity bidirectional conversion between modern Unicode and legacy ANSI (SutonnyMJ) supporting plain text and batch `.docx`, `.doc`, `.pdf`, and `.txt` files, plus live word/character/sentence/line stats.
* **Office Conveniences & Inline Tools:** Script-aware Kothay (`Ctrl+Alt+W`), Inline Quick Calculator (`<expr>= + Enter`), Inline Banglish (`Ctrl+Alt+P`), Digit Toggle (`Ctrl+Alt+D`), Revised 2019 Bangla Date & Snippet Picker (`Ctrl+;`), and optional Per-App Auto-Switch.
* **100% Offline & Private:** Zero keystroke logging, zero telemetry, zero accounts, zero background network calls in Store builds (`GetCurrentPackageFullName`).
* **Fail-Safe Robustness:** Native `x64` & `x86` (WOW64) TSF COM service with panic catch barriers and an automatic 5-error watchdog.

---

<a name="বাংলা"></a>
## বাংলা

বর্ণমালা (Bornomala) হলো সম্পূর্ণ বিনামূল্যে, বিজ্ঞাপনমুক্ত, উন্মুক্ত এবং শতভাগ নিরাপদ একটি আধুনিক বাংলা টাইপিং স্যুট। এটি তৈরি করেছে **[রূপসী ওপেন ল্যাবস (Ruposhi Open Labs)](https://github.com/RuposhiOpenLabs)** (প্রধান ডেভেলপার: **[রায়ান শেলবি / Ryan Shelby](https://github.com/MdSagorMunshi/)**)।

বাংলাদেশে সরকারি দপ্তর, আদালত, প্রেস ও প্রকাশনা প্রতিষ্ঠান, এবং শিক্ষা প্রতিষ্ঠানে এখনও অনেকে পুরোনো লাইসেন্সড সফটওয়্যারের ক্র্যাকড কপি ব্যবহার করতে বাধ্য হন, যা প্রায়ই ক্ষতিকর ম্যালওয়্যার ও ভাইরাসে আক্রান্ত থাকে। বর্ণমালা এই সমস্যার স্থায়ী ও আধুনিক সমাধান।

### প্রধান সুবিধাসমূহ
1. **ক্লাসিক ফিক্সড লেআউট (ইউনিকোড):** ২০ বছরের পরিচিত ফিক্সড কিবোর্ড লেআউট হুবহু অপরিবর্তিত রেখে আধুনিক ইউনিকোড বাংলা টাইপিং (`Ctrl+Alt+V`)।
2. **ক্লাসিক এএনএসআই লেআউট (সুতোন্নীএমজে):** পুরনো সরকারি ফর্ম ও দলিলের জন্য সুতোন্নী ফন্ট উপযোগী লেগ্যাসি এএনএসআই টাইপিং (`Ctrl+Alt+B`)।
3. **ফোনেটিক টাইপিং (অভ্র ১০০% সামঞ্জস্যপূর্ণ):** ইংরেজি হরফে লিখে খাঁটি বাংলা উচ্চারণভিত্তিক টাইপিং (`Ctrl+Space` বা `F12`)। অভ্র ৫.৬.০ এর ২৮৯টি রুল, ২,৪৭২টি অটো-কারেক্ট এন্ট্রি, ১,৫৯,০০০+ শব্দের এফএসটি ডিকশনারি ও ৭৩৭টি প্রত্যয় অন্তর্ভুক্ত। টাইপ করার সাথে সাথে রিয়েল-টাইম **লাইভ ইনলাইন কম্পোজিশন** ও ক্যারেটের নিচে নো-ফোকাস **ফ্লোটিং ক্যান্ডিডেট প্রিভিউ উইন্ডো** দৃশ্যমান হয়। এছাড়াও এতে রয়েছে কনটেক্সট-সচেতন র‍্যাংকিং ও কাস্টম সংক্ষেপণ।
4. **স্বয়ংক্রিয় স্টার্টআপ ও ক্লাসিক স্প্ল্যাশ স্ক্রিন:** কম্পিউটার চালু হলে বা অ্যাপ ওপেন করলে বিজয় বা একুশের ন্যায় স্ক্রিনের মাঝখানে পরিচিত স্টার্টআপ স্প্ল্যাশ স্ক্রিন দেখাবে এবং ২.৫ সেকেন্ড পর নিজে নিজেই লুকিয়ে যাবে।
5. **শক্তিশালী সর্বজনীন ডকুমেন্ট রূপান্তরক (DOCX, DOC, PDF, TXT):** কোনো ফরম্যাটিং বা লেআউট পরিবর্তন ছাড়াই মূল টেবিল, ছবি, মার্জিন ও স্টাইল অক্ষুণ্ণ রেখে ওয়ার্ড ডকুমেন্ট (`.docx`, `.doc`), পিডিএফ (`.pdf`) এবং প্লেইন টেক্সট ফাইল দ্বিমুখীভাবে ইউনিকোড এবং সুতোন্নী এএনএসআই-তে রূপান্তর।
6. **অফিসিয়াল সহায়তা টুলস:**
   * চেকে বা নথিতে টাকার পরিমাণ কথায় লেখা (টাকা ও পয়সা — বাংলা ও ইংরেজিতে)।
   * বাংলাদেশ সরকারের ২০১৯ সালের সংশোধিত বাংলা ক্যালেন্ডার অনুযায়ী তারিখ রূপান্তর।
   * ইংরেজি ও বাংলা সংখ্যার তাৎক্ষণিক পরিবর্তন।
   * সরকারি মেমো ও স্মারক দ্রুত টাইপ করার টেক্সট এক্সপ্যান্ডার।
7. **১০০% অফলাইন ও নিরাপদ:** কোনো কি-লগিং নেই, কোনো ডেটা সংগ্রহ বা ইন্টারনেটে পাঠানো হয় না। কোনো বিজ্ঞাপন বা ক্র্যাকের ঝামেলা নেই।

---

## Workspace Architecture

| Crate | Purpose |
|---|---|
| [`bornomala-app`](crates/bornomala-app) | Native Windows application entry point, floating toolbar, Desi-themed Converter UI, settings, and tray integration. |
| [`bornomala-engine`](crates/bornomala-engine) | Pure Rust platform-agnostic core: Unicode engine, ANSI engine, Universal Document Converter (DOCX, DOC, PDF, TXT), and Office Conveniences. |
| [`bornomala-phonetic`](crates/bornomala-phonetic) | 100% Avro 5.6.0 compatible standalone phonetic transliteration engine, 159k word FST dictionary, suffix engine, candidate ranking, and beyond-Avro n-gram learning. |
| [`bornomala-tsf`](crates/bornomala-tsf) | Windows Text Services Framework (TSF) in-process COM DLL with live inline composition, candidate window, panic catch boundaries, and watchdog protection. |
| [`bornomala-ui`](crates/bornomala-ui) | Design system, bilingual localization (BN/EN), themes (Light/Dark/High-Contrast/Large-Text), and vector renderer. |
| [`bornomala-update`](crates/bornomala-update) | Ed25519 cryptographic signature & SHA-256 hash verifier, anti-tamper checking, and rollback protection. |
| [`bornomala-cli`](crates/bornomala-cli) | Terminal utility for text and document conversion, amount in words, calendar calculation, and typing inspection. |
| [`bornomala-lab`](crates/bornomala-lab) | Interactive full-screen terminal typing lab with side-by-side Unicode and ANSI visualizers. |
| [`bornomala-spec-tools`](crates/bornomala-spec-tools) | Automated specification and test vector validation runner. |

---

## Quick Start & Usage

### 1. Build and Run Tests (Linux / Windows)
```bash
# Clone the repository
git clone https://github.com/RuposhiOpenLabs/bornomala.git
cd bornomala

# Run all test suites across all crates
cargo test --workspace

# Validate all ground-truth test vectors
cargo run -p bornomala-spec-tools
```

### 2. Interactive Terminal Lab
```bash
cargo run -p bornomala-lab
```

### 3. CLI Conversion, Spellcheck, Repair & Conveniences
```bash
# Convert Unicode <-> SutonnyMJ ANSI
cargo run -p bornomala-cli -- convert --to-ansi "আমার সোনার বাংলা"
cargo run -p bornomala-cli -- convert --to-unicode "Avgvi ‡mvbvi evsjv"

# Offline spellcheck, broken Unicode/ANSI repair, & Juktoborno lookup
cargo run -p bornomala-cli -- spell --fix "আমার সোনার বাংলা পরিক্ষা"
cargo run -p bornomala-cli -- repair "Avgvi †mvbvi evsjv"
cargo run -p bornomala-cli -- juk --layout unijoy "ক্ষ"

# Number to words & Revised Bangla Date
cargo run -p bornomala-cli -- amount --currency 125000.75
cargo run -p bornomala-cli -- date 2026-12-16
```

### 4. Download, Windows Installable Setup & Preloaded Fonts

<a href="https://apps.microsoft.com/detail/9mvfpwg3sjfd">
  <img src="https://get.microsoft.com/images/en-us%20dark.svg" width="180" alt="Get Bornomala from Microsoft Store" />
</a>

* **Official Microsoft Store (Recommended):** [Download Bornomala on Microsoft Store](https://apps.microsoft.com/detail/9mvfpwg3sjfd) (automatic Store updates)
* **GitHub Releases (Setup & Portable ZIP):** [Latest Release (`v1.2.0`)](https://github.com/RuposhiOpenLabs/bornomala/releases/latest)
* **Local Installer Build Path:** `target/installer/Bornomala-Setup-v1.2.0.exe`
* **Custom Animated Setup Wizard:** Modern UI with smooth lazy animations, step-by-step guidance, and professional Terms & Conditions ([`TERMS.md`](TERMS.md)).
* **10 Preloaded Government, Classic & Artistic Fonts:**
  1. `Nikosh.ttf` (Government Unicode Standard)
  2. `NikoshBAN.ttf` (Bengali Typography Variant)
  3. `NikoshGrameen.ttf` (Grameen Display Variant)
  4. `NikoshLight.ttf` (Light Weight Variant)
  5. `NikoshLightBan.ttf` (Light Print Variant)
  6. `SutonnyMJ Regular.ttf` (Classic ANSI Font for Land Registry & Publishing)
  7. `AdorshoLipi_20-07-2007.ttf` (Literary & Educational Standard)
  8. `Bangla.ttf` (Universal OpenType Font)
  9. `SumiBrush-Regular.ttf` (Artistic Calligraphic Bangla Font)
  10. `SumiBrush-Bold.ttf` (Artistic Calligraphic Bold Bangla Font)
* **Interactive Font Conflict Resolution:**
  If any of these fonts already exist on your system, the setup shows an interactive prompt offering **Install All (Replace All)**, **Skip All (Keep Existing)**, or **Per-Font Decision (Ask Each Font)**.
* **Automatic System Refresh:** The setup automatically broadcasts `WM_FONTCHANGE` upon completion so MS Word, Photoshop, Excel, and Illustrator immediately recognize the fonts without requiring a reboot.
* **Auto-Startup & Splash Screen:** Optionally registers Bornomala in Windows startup to display the Bijoy/Ekushe-style splash screen on launch.

```bash
# Preview animated setup UI in your browser:
cargo run -p bornomala-cli -- setup --html assets/installer_preview.html

# List preloaded fonts and inspect encoding support:
cargo run -p bornomala-cli -- fonts list

# Cross-compile the Windows Installer directly on Linux:
cd installer && makensis bornomala_setup.nsi
```

### 5. Manual Registration Scripts (Portable / Dev Mode)
If running portable binaries without the NSIS installer:
```cmd
REM 1. Register TSF input method service (per-user, no admin required)
scripts\register_user.bat

REM 2. Enable Windows auto-startup on logon (with Bijoy/Ekushe style splash screen)
scripts\enable_autostart.bat
```
*(No administrator rights required. Registers safely into `HKCU`.)*

To disable auto-startup at any time, run:
```cmd
scripts\disable_autostart.bat
```

---

## Support & Community
* **Microsoft Store:** [Bornomala on Microsoft Store](https://apps.microsoft.com/detail/9mvfpwg3sjfd)
* **Organization:** [Ruposhi Open Labs](https://github.com/RuposhiOpenLabs)
* **Lead Developer:** [Ryan Shelby](https://github.com/MdSagorMunshi/)
* **Direct Support Email:** [ryn@disr.it](mailto:ryn@disr.it)
* **Bug Reports & Issues:** [GitHub Issues](https://github.com/RuposhiOpenLabs/bornomala/issues)

---

## Documentation
* [Project Wiki & Complete Guide](WIKI.md)
* [Architecture Overview](ARCHITECTURE.md)
* [User Manual & Shortcuts](MANUAL.md)
* [Privacy Policy](PRIVACY.md)
* [Reverse Engineering Specification & Evidence](SPECIFICATION.md)
* [Architectural Decisions Log](DECISIONS.md)
* [Windows Verification Register](WINDOWS_VERIFICATION.md)
* [Security & Disclosure Policy](SECURITY.md)

---

## License
Released under the [GNU General Public License v3.0 (GPLv3)](LICENSE).  
Copyright © 2026 Ruposhi Open Labs & Ryan Shelby. <ryn@disr.it>
