#!/bin/sh
# Builds the BurnCraft user manual PDF from docs/manual/manual.html.
#
#   sh scripts/build-manual.sh
#
# Requires WeasyPrint (https://weasyprint.org/). The PDF is checked in; this script is only
# needed when the manual source or its screenshots change.
set -eu

cd "$(dirname "$0")/.."
WEASYPRINT=${WEASYPRINT:-weasyprint}

if ! command -v "$WEASYPRINT" >/dev/null 2>&1; then
    echo "error: WeasyPrint is not installed or WEASYPRINT does not point at it." >&2
    echo "Install it with: python3 -m pip install weasyprint" >&2
    echo "Or run: WEASYPRINT=/path/to/venv/bin/weasyprint sh scripts/build-manual.sh" >&2
    exit 1
fi

"$WEASYPRINT" docs/manual/manual.html docs/manual/BurnCraft-User-Manual.pdf
echo "Built docs/manual/BurnCraft-User-Manual.pdf"
