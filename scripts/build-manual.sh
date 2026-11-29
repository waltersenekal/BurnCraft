#!/bin/sh
# Builds the BurnCraft user manual PDF from docs/manual/manual.html.
#
#   sh scripts/build-manual.sh
#
# Requires WeasyPrint (https://weasyprint.org/). The PDF is checked in; this script is only
# needed when the manual source, the screenshots or the app version change.
set -eu

cd "$(dirname "$0")/.."
WEASYPRINT=${WEASYPRINT:-weasyprint}
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
OUT=$(pwd -P)/docs/manual/BurnCraft-User-Manual.pdf

if ! command -v "$WEASYPRINT" >/dev/null 2>&1; then
    echo "error: WeasyPrint is not installed or WEASYPRINT does not point at it." >&2
    echo "Install it with: python3 -m pip install weasyprint" >&2
    echo "Or run: WEASYPRINT=/path/to/venv/bin/weasyprint sh scripts/build-manual.sh" >&2
    exit 1
fi

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
cp -R docs/manual/assets "$TMP/assets"
sed "s/{{VERSION}}/$VERSION/g" docs/manual/manual.html > "$TMP/manual.html"
sed "s/{{VERSION}}/$VERSION/g" docs/manual/manual.css > "$TMP/manual.css"
"$WEASYPRINT" "$TMP/manual.html" "$OUT"
echo "Built docs/manual/BurnCraft-User-Manual.pdf (BurnCraft $VERSION)"
