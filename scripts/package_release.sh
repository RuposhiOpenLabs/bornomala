#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

VERSION="${1:-$(grep -m1 '^version = ' Cargo.toml | cut -d '"' -f2)}"
DIST_DIR="$ROOT_DIR/target/release-dist"
PORTABLE_NAME="Bornomala-v${VERSION}-portable-windows-x64"
STAGE_ROOT="$ROOT_DIR/target/release-stage"
STAGE_DIR="$STAGE_ROOT/$PORTABLE_NAME"
SETUP_NAME="Bornomala-Setup-v${VERSION}.exe"
ZIP_NAME="${PORTABLE_NAME}.zip"

echo "==> Building Bornomala v${VERSION} Windows release binaries..."
cargo build --release --target x86_64-pc-windows-gnu -p bornomala-app -p bornomala-cli -p bornomala-tsf
cargo build --release --target i686-pc-windows-gnu -p bornomala-tsf

echo "==> Building NSIS installer (installer/bornomala_setup.nsi)..."
mkdir -p "$ROOT_DIR/target/installer" "$DIST_DIR"
makensis installer/bornomala_setup.nsi

echo "==> Staging Portable Windows x64 package..."
rm -rf "$STAGE_DIR"
mkdir -p \
  "$STAGE_DIR/data/layouts" \
  "$STAGE_DIR/assets/branding" \
  "$STAGE_DIR/fonts" \
  "$STAGE_DIR/scripts"

cp target/x86_64-pc-windows-gnu/release/bornomala.exe "$STAGE_DIR/bornomala.exe"
cp target/x86_64-pc-windows-gnu/release/bornomala-cli.exe "$STAGE_DIR/bornomala-cli.exe"
cp target/x86_64-pc-windows-gnu/release/bornomala_tsf.dll "$STAGE_DIR/bornomala_tsf.dll"
cp target/i686-pc-windows-gnu/release/bornomala_tsf.dll "$STAGE_DIR/bornomala_tsf_x86.dll"

cp installer/bornomala.ico "$STAGE_DIR/bornomala.ico"
cp installer/terms.txt "$STAGE_DIR/TERMS.txt"
cp PRIVACY.md "$STAGE_DIR/PRIVACY.md"
cp README.md "$STAGE_DIR/README.md"
cp LICENSE "$STAGE_DIR/LICENSE"

cp data/layouts/*.json "$STAGE_DIR/data/layouts/"
cp \
  assets/branding/startup_screen_bn.bmp \
  assets/branding/startup_screen_bn.png \
  assets/branding/startup_screen_en.png \
  assets/branding/logo.png \
  assets/branding/bornomala_logo_mark.png \
  assets/branding/bornomala_icon_512.png \
  "$STAGE_DIR/assets/branding/"
cp fonts/*.ttf "$STAGE_DIR/fonts/"
cp scripts/*.bat scripts/*.ps1 "$STAGE_DIR/scripts/"

echo "==> Archiving ${ZIP_NAME}..."
mkdir -p "$DIST_DIR"
rm -f "$DIST_DIR/$ZIP_NAME" "$DIST_DIR/$SETUP_NAME"
(cd "$STAGE_ROOT" && zip -qr "$DIST_DIR/$ZIP_NAME" "$PORTABLE_NAME")
rm -rf "$STAGE_ROOT"
cp "$ROOT_DIR/target/installer/${SETUP_NAME}" "$DIST_DIR/${SETUP_NAME}"

SETUP_SHA="$(sha256sum "$DIST_DIR/$SETUP_NAME" | awk '{print $1}')"
ZIP_SHA="$(sha256sum "$DIST_DIR/$ZIP_NAME" | awk '{print $1}')"
SETUP_SIZE="$(du -h "$DIST_DIR/$SETUP_NAME" | awk '{print $1}')"
ZIP_SIZE="$(du -h "$DIST_DIR/$ZIP_NAME" | awk '{print $1}')"

cat > "$DIST_DIR/SHA256SUMS.txt" <<EOF
${SETUP_SHA}  ${SETUP_NAME}
${ZIP_SHA}  ${ZIP_NAME}
EOF

python3 - "$DIST_DIR/RELEASE_NOTES_v${VERSION}.md" "$VERSION" "$SETUP_NAME" "$SETUP_SIZE" "$SETUP_SHA" "$ZIP_NAME" "$ZIP_SIZE" "$ZIP_SHA" <<'PY'
import sys

out_path, ver, setup_name, setup_size, setup_sha, zip_name, zip_size, zip_sha = sys.argv[1:9]
notes = f"""# Bornomala (বর্ণমালা) v{ver}

> **"Your mother tongue doesn't need a license key."**  
> আপনার মাতৃভাষার জন্য কোনো লাইসেন্স কি-র প্রয়োজন নেই।  
> **No crack. No virus. No invoice.**

---

## ✨ What's New & Improved in v{ver}

### 1. Offline Bangla Productivity Tools (New in v1.2.0)
- **Offline Bangla Spellchecker & Word Fixer (`Ctrl+Alt+S` / Converter Tab 1):** 159k+ offline dictionary FST with Bengali confusion pairs (`শ/ষ/স`, `ি/ী`, `ু/ূ`, `ন/ণ`, `ব/ভ`), inflectional suffix awareness, inline selected-text fixing (`Ctrl+Alt+S`), and `bornomala-cli spell`.
- **Unicode Mojibake & Broken Encoding Doctor (Converter Tab 1):** 1-click auto-detection & repair (`🩺 অটো-ডিটেক্ট ও মেরামত`) for SutonnyMJ ANSI, split dependent vowels (`ে+া ➔ ো`, `ে+ৗ ➔ ৌ`), decomposed nuktas (`ড+় ➔ ড়`), visually reversed PDF pre-kars (`ি/ে/ৈ`), and duplicate hasanta, plus `bornomala-cli repair`.
- **Juktoborno Key-Finder & Symbol Palette (`Layout Viewer` Tabs 2 & 3):** Searchable 70+ Bengali conjunct catalog showing character breakdown, phonetic hints, and active layout physical keystrokes (`UniJoy`, `Probhat`, `National`, etc.), plus categorized Bengali, currency, typography, and math symbol tiles (`bornomala-cli juk`).

### 2. Microsoft Store Startup Fix & Updater UI Refresh
- **Fixed Microsoft Store (MSIX) Auto-Startup:** Enabled `desktop:StartupTask` (`BornomalaStartupTask`) by default in `AppxManifest.xml.template` and added WinRT `Windows.ApplicationModel.StartupTask` COM interop so Store builds auto-sync and respect Windows Startup Settings cleanly.
- **Updated Update Prompt & Post-Update Changelog:** Added a scrollable live release-notes preview & file-size badge directly inside `UpdatePromptWindow` plus refreshed v1.2.0 highlights in `ChangelogWindow`.

### 3. Core Typing, TSF COM & Conversions
- **Keyboard Layouts & TSF COM (`x64`/`x86`):** Classic Unicode, SutonnyMJ ANSI, Avro-compatible Phonetic (with Smart Memory v2 `BORNMEM2`), UniJoy, National (Jatiya), Probhat, custom `.json` layout import, and event-driven Per-App Mode Switching.
- **Inline Macros & Document Suite:** Inline quick calculator (`<expr>= + Enter`), script-aware plain `Ctrl+Alt+W` Kothay, inline Banglish (`Ctrl+Alt+P`), digit toggle (`Ctrl+Alt+D`), snippet/Bangla date picker (`Ctrl+;`), batch `.docx/.doc/.pdf/.txt` conversion, 25 custom SVG menu icons, and Dark/High-Contrast themes.

---

## 🔒 100% Offline & Privacy First

- Zero keystroke logging & zero telemetry
- 100% offline processing on device
- Open Source GNU GPL-3.0-or-later ([Source Code](https://github.com/RuposhiOpenLabs/bornomala))

---

## 📦 Release Assets & Checksums

| Asset | Description | Size | SHA-256 Checksum |
| --- | --- | --- | --- |
| `{setup_name}` | Official Windows 10/11 Setup Installer | {setup_size} | `{setup_sha}` |
| `{zip_name}` | Portable Standalone x64 ZIP Archive | {zip_size} | `{zip_sha}` |

BORNOMALA_SHA256:{setup_sha}
"""
with open(out_path, "w", encoding="utf-8") as f:
    f.write(notes)
PY

echo "==> Release assets ready in $DIST_DIR:"
ls -lh "$DIST_DIR/$SETUP_NAME" "$DIST_DIR/$ZIP_NAME" "$DIST_DIR/SHA256SUMS.txt" "$DIST_DIR/RELEASE_NOTES_v${VERSION}.md"
cat "$DIST_DIR/SHA256SUMS.txt"
