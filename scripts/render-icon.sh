#!/bin/sh
# Renders assets/icons/icon-<size>.png from assets/brand/etchray.svg.
# The artwork is 720x695; each size is rendered at the right height, then
# centred on a transparent square so the app icon stays square.
set -eu
cd "$(dirname "$0")/.."
SRC=assets/brand/etchray.svg
OUT=assets/icons
mkdir -p "$OUT"
for size in 16 20 24 32 40 48 64 128 256 512 1024; do
    h=$(awk -v s="$size" 'BEGIN { printf "%d", s * 694.743 / 720.011 + 0.5 }')
    tmp="$OUT/.tmp-$size.png"
    inkscape "$SRC" --export-type=png --export-width="$size" --export-height="$h" \
        --export-filename="$tmp" >/dev/null 2>&1
    convert "$tmp" -background none -gravity center -extent "${size}x${size}" \
        -filter Lanczos -strip "$OUT/icon-$size.png"
    rm -f "$tmp"
done
echo "rendered: $(ls "$OUT"/icon-*.png | wc -l) sizes"
