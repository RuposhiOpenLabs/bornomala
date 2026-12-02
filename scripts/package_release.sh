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

### 1. Layouts, Typing Modes & Native Windows TSF COM
- **Added Keyboard Layouts & Custom Importer:** Includes **UniJoy**, **National (Jatiya)**, and **Probhat** alongside Classic Unicode & SutonnyMJ ANSI, plus custom `.json` layout import in Settings.
- **Native Windows TSF COM (`bornomala_tsf.dll`):** Shipped for both `x64` and `x86` (`WOW6432Node` direct COM registration) with fail-safe panic barriers and `PassThrough` coordination.
- **Improved Per-App Auto-Switch (Opt-In):** Replaced blocking 250ms process polling and mutex re-entry with instant event-driven `SetWinEventHook` focus tracking, UWP `ApplicationFrameHost.exe` unwrapping, per-app session memory, and TSF alignment.

### 2. Smart Productivity & Conversions
- **Smart Phonetic Word Learning v2 (`BORNMEM2`):** Time-decayed frequency + recency ranking, previous-word bigram context learning, Backspace self-correction signals, fuzzy stem matching, and encrypted atomic persistence with Settings reset control.
- **Script-Aware Plain Kothay (`Ctrl+Alt+W`):** Converts English digits (`420` ➔ `Four Hundred Twenty`) and Bangla digits (`৪২০` ➔ `চারশত বিশ` with joined `শত`) cleanly without unnecessary currency text by default (currency words remain opt-in via Converter Tab 3 / CLI `--currency`).
- **Inline Quick Calculator (`<expr>= + Enter`):** Evaluate math expressions inline across apps in English or Bangla digits (e.g. `125*8= + Enter` ➔ `1000`, `৪২০+৮০= + Enter` ➔ `৫০০`) including NumPad operators.
- **Quick Inline Hotkeys:** Select text or cursor word and convert **Banglish ➔ Bangla** (`Ctrl+Alt+P`) or toggle **Digits `0-9` ⇄ `০-৯`** (`Ctrl+Alt+D`), plus **Unicode ⇄ Bijoy ANSI** (`Ctrl+Alt+R`), **Bangla Date & Snippet Picker** (`Ctrl+;`), and **Visual On-Screen Keyboard**.
- **Converter Batch Processing & Live Stats:** Layout-preserving batch conversion across `.docx` / `.doc` / `.pdf` / `.txt` plus live word, character, sentence, and line counters.

### 3. UI Polish, Themes & Store Readiness
- **Hover-Expandable Menus & 25 Custom SVG Icons:** Reorganized tray/toolbar menus into collapsible groups with logo-themed vector icons.
- **Mode-Switch OSD Toast & Themes:** Click-through non-stealing pill OSD on mode switches plus Light, Dark Emerald, and High-Contrast themes with custom Win10/11 title bar chrome.
- **Privacy & Store-Safe Detection:** Added bilingual [PRIVACY.md](https://github.com/RuposhiOpenLabs/bornomala/blob/main/PRIVACY.md) and dynamic `GetCurrentPackageFullName` Store MSIX container awareness.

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
