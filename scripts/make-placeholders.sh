#!/bin/sh
# Generates EtchRay-branded placeholder imagery while real screenshots are pending.
# Run from the repo root: sh scripts/make-placeholders.sh
set -eu
cd "$(dirname "$0")/.."

ICON=assets/icons/icon-256.png
NAVY='#0a1128'; PANEL='#0e1731'; CYAN='#2fc4ff'; MUTED='#9fb0d0'

# make <out> <w> <h> <title> <subtitle>
make() {
    out=$1; w=$2; h=$3; title=$4; sub=$5
    isz=$(( w < h ? w : h )); isz=$(( isz / 5 ))
    [ "$isz" -lt 48 ] && isz=48
    fs=$(( h / 10 )); [ "$fs" -lt 18 ] && fs=18; [ "$fs" -gt 44 ] && fs=44
    ss=$(( h / 26 )); [ "$ss" -lt 11 ] && ss=11; [ "$ss" -gt 18 ] && ss=18
    convert -size "${w}x${h}" gradient:"#0d1530-#070b18" \
        -fill "$NAVY" -draw "rectangle 0,0 $w,$h" \
        -fill "$PANEL" -draw "rectangle 0,0 $w,64" \
        -fill "$CYAN" -draw "rectangle 0,62 $w,65" \
        \( "$ICON" -resize "${isz}x${isz}" \) -gravity center -geometry "+0-$(( h / 6 ))" -composite \
        -gravity center -font DejaVu-Sans-Bold -pointsize "$fs" -fill white -annotate "+0+$(( h / 22 ))" "EtchRay" \
        -gravity center -font DejaVu-Sans -pointsize "$ss" -fill "$MUTED" -annotate "+0+$(( h / 22 + fs ))" "$title" \
        -gravity center -font DejaVu-Sans -pointsize "$(( ss - 3 ))" -fill "$MUTED" -annotate "+0+$(( h / 22 + fs + ss ))" "$sub" \
        -gravity south -font DejaVu-Sans -pointsize "$(( ss - 2 ))" -fill "$CYAN" -annotate "+0+$(( h / 14 ))" "Preview placeholder — new screenshot pending" \
        "$out"
    echo "  $out  ${w}x${h}"
}

echo "screenshots:"
make assets/screenshots/main-window.png 1600 976 "Laser design workspace" "Canvas, layer list and the Art tab in one window"
make docs/manual/assets/workspace-annotated.png 1920 1008 "Annotated workspace" "Numbered regions of the main window"
make docs/manual/assets/art-panel.png 732 468 "Art tab" "Shape library and ready-made artwork"
make docs/manual/assets/cut-settings-dialog.png 735 325 "Cut settings" "Speed, power, passes and interval"
make docs/manual/assets/devices-dialog.png 570 295 "Devices" "Find a laser or add a machine"
make docs/manual/assets/preview.png 1200 625 "Preview" "Simulated job with a time estimate"
make docs/manual/assets/test-patterns-dialog.png 495 340 "Test patterns" "Speed, power, interval and kerf"
make docs/manual/assets/about-dialog.png 435 315 "About EtchRay" "Version, build and project lineage"

echo "icons:"
cp "$ICON" docs/manual/assets/icon.png
convert assets/icons/icon-512.png -resize 256x256 assets/icon.png
montage assets/icons/icon-16.png assets/icons/icon-24.png assets/icons/icon-32.png \
        assets/icons/icon-48.png assets/icons/icon-64.png assets/icons/icon-128.png \
        assets/icons/icon-256.png -tile 7x1 -geometry +6+6 -background "$NAVY" \
        -gravity center assets/icon-sizes.png
echo "  assets/icon.png, assets/icon-sizes.png, docs/manual/assets/icon.png"
