#!/bin/bash
# Genera assets/icon.icns a partir de assets/icon-1024.png.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SOURCE="$ROOT/assets/icon-1024.png"
OUTPUT="$ROOT/assets/icon.icns"
ICONSET="$(mktemp -d)/QrStyle.iconset"

if [[ ! -f "$SOURCE" ]]; then
  echo "No existe $SOURCE" >&2
  exit 1
fi

mkdir -p "$ICONSET"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" "$SOURCE" --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
  sips -z "$((size * 2))" "$((size * 2))" "$SOURCE" --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns -o "$OUTPUT" "$ICONSET"
echo "Icono generado: $OUTPUT"
