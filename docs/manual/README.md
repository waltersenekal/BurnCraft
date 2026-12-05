# BurnCraft user manual

The distributable manual is **`BurnCraft-User-Manual.pdf`**.

- `manual.html` and `manual.css` are the source.
- `assets/` contains the app screenshots and the demonstration sign used in them.
- `BurnCraft-User-Manual.pdf` is the generated A4 PDF that ships with the Windows zip and the
  macOS app bundle.

## Rebuilding the PDF

The manual is rendered with [WeasyPrint](https://weasyprint.org/). It is a Python package with
Pango as a system dependency. Install it once, then run the build script:

```bash
python3 -m pip install weasyprint
sh scripts/build-manual.sh
```

To use an existing virtual environment or a different executable:

```bash
WEASYPRINT=/path/to/venv/bin/weasyprint sh scripts/build-manual.sh
```

The script writes `docs/manual/BurnCraft-User-Manual.pdf` and leaves the HTML source unchanged.
The checked-in PDF is the copy to distribute; the build script is only needed when the text or
screenshots change.

## Screenshots

The screenshots are from BurnCraft 0.2.1, running with a demonstration sign and a GRBL profile.
They were taken from the real app, not mocked up. If you change a dialog significantly, update the
matching image in `assets/` and the figure in `manual.html`.

## Versioning

The manual uses `{{VERSION}}` in its HTML and CSS. `scripts/build-manual.sh` fills it from the
workspace version in `Cargo.toml`, so the cover and page header follow the current release. The
exact build branch and commit are shown by **Help → About BurnCraft** in the app.
