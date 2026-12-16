# Bornomala (বর্ণমালা) — User Manual & Keyboard Guide

**Release:** v1.2.0  
**Publisher:** [Ruposhi Open Labs](https://github.com/RuposhiOpenLabs)  
**Developer:** [Ryan Shelby](https://github.com/MdSagorMunshi/)  
**Support Email:** [ryn@disr.it](mailto:ryn@disr.it)  

---

## 1. Quick Start Guide (দ্রুত শুরু)

Bornomala provides seamless Bangla typing across all applications on Windows 10 and 11 (supports **Avro Phonetic**, **Classic Unicode**, **SutonnyMJ ANSI**, **UniJoy**, **National/Jatiya**, **Probhat**, and custom `.json` layouts).

### Hotkey Summary (শর্টকাটসমূহ)

| Hotkey | Action / Mode | বাংলা বিবরণ |
|---|---|---|
| **Ctrl + Space** / **F12** | Toggle Phonetic (Banglish) / English | ফোনেটিক মোড চালু বা বন্ধ |
| **Ctrl + Alt + V** | Switch to Classic Unicode Mode | ক্লাসিক ইউনিকোড ফিক্সড লেআউট |
| **Ctrl + Alt + B** | Switch to Classic ANSI (SutonnyMJ) Mode | ক্লাসিক এএনএসআই (সুতোন্নী ফন্ট) |
| **Ctrl + Alt + E** | Switch to English Pass-Through | ইংরেজি মোড (Pass-Through) |
| **Ctrl + Alt + C** | Open Bornomala Converter Window | কনভার্টার উইন্ডো খুলুন |
| **Ctrl + Alt + R** | Inline Selection / Word Convert (Unicode ⇄ ANSI) | নির্বাচিত টেক্সট বা শব্দ রূপান্তর |
| **Ctrl + Alt + W** | Script-Aware Number to Words (Kothay) | সংখ্যা থেকে কথায় রূপান্তর |
| **Ctrl + Alt + P** | Inline Banglish → Bangla | বাংলিশ থেকে বাংলায় রূপান্তর |
| **Ctrl + Alt + D** | Toggle Bangla / English Numerals (`0-9` ⇄ `০-৯`) | সংখ্যা পরিবর্তন (০-৯ ⇄ 0-9) |
| **Ctrl + Alt + S** | Offline Bangla Spellchecker (Inline Fix) | নির্বাচিত বাংলা বানান সংশোধন |
| **`<expr>=` + Enter** | Inline Quick Calculator | যেকোনো অ্যাপে তাৎক্ষণিক হিসাব |
| **Ctrl + ;** | Bangla Date & Official Snippet Picker | বাংলা তারিখ ও অফিসিয়াল স্নিপেট পিকার |

*(All shortcuts are customizable in **Settings → Phonetic & Hotkeys**.)*

---

## 2. Typing Modes (টাইপিং মোডসমূহ)

### 2.1 Classic Fixed Layout (Unicode) — `Ctrl + Alt + V`
This mode uses the traditional Bijoy-style physical keyboard layout but outputs standard, modern Unicode Bangla.

* **Typing Basic Letters:**
  * Press `j` -> `ক`
  * Press `Shift + j` -> `খ`
  * Press `o` -> `গ`
  * Press `Shift + o` -> `ঘ`
* **Typing Vowels with Consonants (কার চিহ্ন):**
  * Type in traditional visual order:
  * `d` + `j` -> `কি` (i-kar before consonant)
  * `c` + `j` -> `কে` (e-kar before consonant)
  * `Shift + c` + `j` -> `কৈ` (oi-kar before consonant)
  * `c` + `j` + `f` -> `কো` (o-kar: e-kar + consonant + a-kar)
  * `c` + `j` + `Shift + x` -> `কৌ` (ou-kar)
* **Typing Conjuncts (যুক্তবর্ণ):**
  * Type first consonant + `g` (hasanta / ্) + second consonant:
  * `j` + `g` + `j` -> `ক্ক` (ক + ক)
  * `j` + `g` + `m` -> `ক্ষ` (ক + ষ)
  * `u` + `g` + `Shift + i` -> `জ্ঞ` (জ + ঞ)
  * `k` + `g` + `k` -> `ত্ত` (ত + ত)
* **Reph and Phala (রেফ ও ফলা):**
  * **Reph (`র্`):** Type consonant + `Shift + a` (natural retroactive flow, e.g. `কম` + `Shift + a` -> `কর্ম`, `j` + `Shift + a` -> `র্ক`), or `Shift + a` before consonant as proactive fallback.
  * **Ya-phala (`্য`):** Type consonant + `z`:
    * `j` + `z` -> `ক্য`
  * **Ra-phala (`্র`):** Type consonant + `Shift + z`:
    * `j` + `Shift + z` -> `ক্র`

---

### 2.2 Classic Fixed Layout (ANSI / SutonnyMJ) — `Ctrl + Alt + B`
Use this mode when working on legacy government forms, land records, or publishing templates where the active font is set to **SutonnyMJ**.

> [!IMPORTANT]
> When typing in Classic ANSI mode, make sure your word processor font is set to **SutonnyMJ** or a compatible legacy ANSI font. If you see English characters like `Avgvi` instead of Bangla, simply select the text and change the font to `SutonnyMJ`.

---

### 2.3 Avro Phonetic Mode — `Ctrl + Space` or `F12`
Type Bangla using natural English letters (transliteration) with 100% Avro compatibility and live inline feedback:

* **Live Inline Composition:** As each letter is pressed, the Bangla word appears immediately at the caret in real time. Space or Enter commits it. Backspace edits the current word seamlessly.
* **Floating Candidate Window:** Anchored directly beneath the caret without stealing focus from your active application. Displays the current Roman text and ranked Bangla candidates.
  * **Select by Number:** Press `1` through `9` to immediately commit candidate $N$.
  * **Navigate:** Press `Down` / `Up` arrow or `Tab` to cycle suggestions.
  * **Cancel:** Press `Escape` to cancel composition and clear preview.
  * **Mouse Support:** Click directly on any suggestion in the floating window to select and commit it.
* **Dictionary & Autocorrect:** 159,000+ words FST dictionary, 2,472 autocorrect entries (e.g. `abong` $\to$ `এবং`), and 737 grammatical suffixes (e.g. `amader`, `deshe`, `boigulo`).
* **Beyond Avro Features:** Contextual prediction based on previous words (`আমার` $\to$ `সোনার`, `গণপ্রজাতন্ত্রী` $\to$ `বাংলাদেশ`), user custom abbreviations (`bd` $\to$ `বাংলাদেশ`), and locally encrypted learning memory.

| What you type | What Bornomala outputs |
|---|---|
| `ami banglay gan gai` | `আমি বাংলায় গান গাই` |
| `amader shonar bangladesh` | `আমাদের সোনার বাংলাদেশ` |
| `Dhaka` | `ঢাকা` |
| `bidyaloy` | `বিদ্যালয়` |
| `kormo` / `korrmo` | `কর্ম` |
| `kormofol` | `কর্মফল` |
| `daktar` | `ডাক্তার` |
| `shikkha` | `শিক্ষা` |
| `sOnar` | `সোনার` |
| `$500` | `৳৫০০` |
| `.` / `..` | `।` / `।।` |
| `k`k` | `কক` (Root escape delimiter) |

---

## 3. Printable Keyboard Cheat-Sheet

```
+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-------+
|  ~  |  !  |  ৥  |  #  |  ৳  |  %  |  ৲  |  ঁ  |  *  |  (  |  )  |  _  |  +  | BACK  |
|  `  |  ১  |  ২  |  ৩  |  ৪  |  ৫  |  ৬  |  ৭  |  ৮  |  ৯  |  ০  |  -  |  =  | SPACE |
+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-------+
| TAB   |  ং  |  য়  |  ঢ  |  ফ  |  ঠ  |  ছ  |  ঝ  |  ঞ  |  ঘ  |  ঢ়  |  {  |  }  |   |   |
|       |  ঙ  |  য  |  ড  |  প  |  ট  |  চ  |  জ  |  হ  |  গ  |  ড়  |  [  |  ]  |   \   |
+-------+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-------+
| CAPS    |  র্  |  ূ  |  ী  |  অ  |  ।  |  ভ  |  খ  |  থ  |  ধ  |  :  |  "  | ENTER   |
|         |  ৃ  |  ু  |  ি  |  া  |  ্  |  ব  |  ক  |  ত  |  দ  |  ;  |  '  |         |
+---------+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----------+
| SHIFT     |  ্র  |  ঔ  |  ৈ  |  ল  |  ণ  |  ষ  |  শ  |  <  |  >  |  ?  | SHIFT     |
|           |  ্য  |  ও  |  ে  |  র  |  ন  |  স  |  ণ  |  ,  |  .  |  /  |           |
+-----------+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+---------------+
| CTRL  | ALT   |                 SPACEBAR                 | ALTGR | ্ (71) | । (71S)|
+-------+-------+------------------------------------------+-------+--------+--------+
```

---

## 4. Office & Bangla Productivity Tools

### 4.1 Number to Words (কথায় রূপান্তর — `Ctrl+Alt+W`)
When drafting cheques, vouchers, tenders, or reports:
* Select a number (e.g. `420` or `৪২০`) and press **`Ctrl+Alt+W`**: English digits convert to plain English words (`Four Hundred Twenty`) and Bangla digits convert to joined Bangla words (`চারশত বিশ`).
* In **Converter → Tab 3 (কথায় রূপান্তর)** or via CLI `--currency`, you can enable currency output (`টাকা/পয়সা মাত্র` or `Taka and Paisa Only`).

### 4.2 Offline Bangla Spellchecker & Broken Encoding Doctor
* **Converter Tab 1 (`✓ বানান পরীক্ষা`) & `Ctrl+Alt+S`:** Checks Bangla spelling offline against the embedded `159k+` FST lexicon with confusion-pair (`শ/ষ/স`, `ি/ী`, `ু/ূ`, `ন/ণ`) and suffix awareness.
* **Encoding Auto-Repair (`🩺 অটো-ডিটেক্ট ও মেরামত`):** Automatically detects and repairs legacy SutonnyMJ ANSI, split dependent vowels (`ে+া → ো`, `ে+ৗ → ৌ`, `অ+া → আ`), decomposed nuktas (`ড়/ঢ়/য়`), and visually reversed PDF pre-kars (`ি/ে/ৈ`).

### 4.3 Juktoborno Key-Finder & Symbol Palette (`Layout Viewer`)
Open **Visual Keyboard Layout Viewer** from the Tray or Floating Toolbar Tools menu to:
* Inspect physical keys for Phonetic, Classic Unicode, UniJoy, National (Jatiya), Probhat, and SutonnyMJ ANSI.
* Search 70+ conjuncts in **🧩 যুক্তবর্ণ খুঁজুন (Juktoborno)** to see exact key sequences for your selected layout.
* Insert Bangla currency, punctuation, typography, and math symbols (`৳`, `।`, `×`, `÷`, `±`, `√`) in **🔣 প্রতীক ও চিহ্ন (Symbols)**.

### 4.4 Revised Bangla Calendar Helper (সরকারি বাংলা ক্যালেন্ডার)
Computes exact dates according to the 2019 Bangladesh Cabinet revision:
* Baishakh to Ashwin (Months 1–6): 31 days each.
* Kartik to Magh (Months 7–10): 30 days each.
* Falgun (Month 11): 29 days (30 days in leap years).
* Chaitra (Month 12): 30 days.

### 4.5 Official Snippet Picker (`Ctrl + ;`) & Text Expander
Press **`Ctrl+;`** or expand `;tag` abbreviations configured in **Settings**:
* `;date` / `;today` / `;tarikh` → Today's Revised 2019 Bangla date
* `;gov` → `গণপ্রজাতন্ত্রী বাংলাদেশ সরকার`
* `;memo` → `স্মারক নং: `
* `;sub` → `বিষয়: `
* `;sal` → Formal salutation block
* `;closing` / `;cc` / `;sign` → Closing, CC, and signature blocks

---

## 5. Troubleshooting & FAQ

**Q: I typed in Microsoft Word and see English symbols like `Avgvi †mvbvi` instead of Bangla.**  
**A:** You are typing in Classic ANSI mode with an English font selected. Select the text and choose `SutonnyMJ` from your font dropdown. Or, if you want modern standard Bangla, switch to **Classic Unicode** (`Ctrl+Alt+V`).

**Q: Does Bornomala need internet access?**  
**A:** No. Bornomala is 100% offline. It has zero network code and will never send your keystrokes anywhere.

**Q: What if Bornomala encounters an issue in an application?**  
**A:** Bornomala has an automated safety watchdog. If 5 consecutive errors occur, it safely bypasses itself into pass-through mode so your active document never hangs or crashes.

---

## 6. Auto Startup & Classic Splash Screen

Bornomala replicates the beloved, familiar visual experience of classic tools like **Bijoy Bayanno** and **Ekushe**:

### 6.1 Startup Splash Screen
* When Bornomala starts up (either automatically when Windows boots or when you manually open the application), an elegant branded splash screen popup appears centered on your screen.
* **Bengali Version by Default:** By default, the startup screen displays the rich Bengali version with authentic typography and artwork (`assets/branding/startup_screen_bn.png`), matching the familiar Ekushe and Bijoy Bayanno experience.
* The splash screen displays the Bornomala logo, version information, publisher & developer credits, and verifies typing engine readiness.
* **Auto-Hide:** After approximately **2.5 seconds** (2500 ms), the startup screen automatically closes itself, leaving the Bornomala floating bar and system tray icon ready in the background.
* **Instant Dismiss:** Typists in a hurry can click the `✕` close button in the top-right corner to dismiss the splash immediately.
* **Asset Location:** Official high-resolution assets are organized in `assets/branding/` (`startup_screen_bn.png`, `startup_screen_en.png`, `logo.png`).

### 6.2 Managing Windows Auto-Startup
* **Microsoft Store Build:** Bornomala declares `BornomalaStartupTask` (`Enabled="true"`) and syncs directly with Windows Startup via the `Windows.ApplicationModel.StartupTask` API when toggled in **Settings → General**.
* **Installer Build:** Configures `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` automatically from **Settings → General**.
* **Portable Scripts (`HKCU`):** Double-click `scripts\enable_autostart.bat` to enable or `scripts\disable_autostart.bat` to disable without admin rights.
* **CLI Management:**
  ```bash
  bornomala-cli autostart enable
  bornomala-cli autostart disable
  bornomala-cli autostart status
  ```

---

## 7. Windows Installer & Preloaded Fonts (ইনস্টলেশন ও প্রিলোডেড ফন্ট)

### 7.1 Windows Installer Package (`Bornomala-Setup-v1.2.0.exe`)
Bornomala provides a native Windows setup wizard built with NSIS (`x64` + `x86` WOW64 TSF COM registration) alongside the official Microsoft Store MSIX package and a standalone portable ZIP:
* **System-Wide Setup (`C:\Program Files\Bornomala`):** Deploys binaries, 10 Bangla fonts, and registers both 64-bit and 32-bit TSF COM services cleanly. *(For non-admin portable setups, extract the Portable ZIP and run `scripts\register_user.bat`.)*
* **In-Place Safe Self-Updater:** Standalone GitHub EXE installs verify `SHA-256` & `Ed25519` signatures and display release notes before applying silent upgrades.
* **Professional Terms & Conditions:** Built-in EULA and offline privacy pledge guarantee that your keystrokes are never logged or transmitted.

### 7.2 Preloaded Fonts & Conflict Resolution
The installer bundles 10 official government, classic, and artistic Bangla fonts:
1. `Nikosh.ttf` — Bangladesh Government standard Unicode font
2. `NikoshBAN.ttf` — Official typography variant
3. `NikoshGrameen.ttf` — Clear high-legibility display variant
4. `NikoshLight.ttf` — Ultra-clean light weight
5. `NikoshLightBan.ttf` — Clean print typography
6. `SutonnyMJ Regular.ttf` — Classic ANSI font for land records and government archives
7. `AdorshoLipi_20-07-2007.ttf` — Standard educational and literary font
8. `Bangla.ttf` — Universal traditional OpenType font
9. `SumiBrush-Regular.ttf` — Artistic calligraphic Bangla font (Regular)
10. `SumiBrush-Bold.ttf` — Artistic calligraphic Bangla font (Bold)

**Conflict Detection Popup:**
If any font already exists on your machine, Bornomala presents an interactive conflict dialog:
* **[Yes / হ্যাঁ]**: Replace with Bornomala's verified preloaded font.
* **[No / না]**: Keep your computer's existing font file untouched.

**Zero-Reboot Font Refresh:**
The installer broadcasts `WM_FONTCHANGE` upon completion so MS Word, Adobe Photoshop, InDesign, and browsers immediately recognize the installed fonts without needing a system restart.

---

## 8. Support, Community & Security Contact
* **GitHub Organization:** [Ruposhi Open Labs](https://github.com/RuposhiOpenLabs)
* **Lead Developer:** [Ryan Shelby](https://github.com/MdSagorMunshi/)
* **Direct Support & Inquiries:** [ryn@disr.it](mailto:ryn@disr.it)
* **Source Repository:** [github.com/RuposhiOpenLabs/bornomala](https://github.com/RuposhiOpenLabs/bornomala)
