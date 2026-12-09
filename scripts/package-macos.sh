#!/bin/bash
# Genera "QR Style.app" y "QR Style.dmg" para macOS.
#
# - Si los objetivos de Rust para Apple Silicon e Intel están instalados,
#   crea un binario universal con lipo.
# - Si no, empaqueta el binario del equipo actual.
#
# Uso: ./scripts/package-macos.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="$(awk -F'"' '/^version = /{print $2; exit}' Cargo.toml)"
DIST="$ROOT/dist"
APP="$DIST/QR Style.app"
DMG="$DIST/QR Style.dmg"

mkdir -p "$DIST"

if [[ ! -f "$ROOT/assets/icon.icns" ]]; then
  echo "Falta assets/icon.icns; generándolo desde assets/icon-1024.png…"
  "$ROOT/scripts/make-icon.sh"
fi

echo "Compilando QR Style ${VERSION}…"
if rustup target list --installed 2>/dev/null | grep -qx "aarch64-apple-darwin" \
  && rustup target list --installed 2>/dev/null | grep -qx "x86_64-apple-darwin"; then
  cargo build --release -p qrstyle-gui --target aarch64-apple-darwin
  cargo build --release -p qrstyle-gui --target x86_64-apple-darwin
  mkdir -p "$ROOT/target/universal"
  lipo -create \
    "$ROOT/target/aarch64-apple-darwin/release/qrstyle-gui" \
    "$ROOT/target/x86_64-apple-darwin/release/qrstyle-gui" \
    -output "$ROOT/target/universal/qrstyle-gui"
  BINARY="$ROOT/target/universal/qrstyle-gui"
else
  cargo build --release -p qrstyle-gui
  BINARY="$ROOT/target/release/qrstyle-gui"
fi

echo "Empaquetando…"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BINARY" "$APP/Contents/MacOS/qrstyle-gui"
cp "$ROOT/assets/icon.icns" "$APP/Contents/Resources/icon.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>es</string>
  <key>CFBundleDisplayName</key>
  <string>QR Style</string>
  <key>CFBundleExecutable</key>
  <string>qrstyle-gui</string>
  <key>CFBundleIconFile</key>
  <string>icon.icns</string>
  <key>CFBundleIdentifier</key>
  <string>app.qrstyle.gui</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>QR Style</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>LSApplicationCategoryType</key>
  <string>public.app-category.utilities</string>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSHumanReadableCopyright</key>
  <string>QR Style · Generador de QR con estilo</string>
</dict>
</plist>
PLIST

# Firma ad hoc: suficiente para ejecutar en local sin cuenta de desarrollador.
codesign --force --deep --sign - "$APP" >/dev/null 2>&1 || true

echo "Creando DMG…"
STAGE="$(mktemp -d)"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
rm -f "$DMG"
hdiutil create \
  -volname "QR Style" \
  -srcfolder "$STAGE" \
  -ov \
  -format UDZO \
  "$DMG" >/dev/null
rm -rf "$STAGE"

echo
echo "Listo:"
echo "  $APP"
echo "  $DMG"
