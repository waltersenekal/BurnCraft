#!/usr/bin/env python3
"""Bump the workspace version of BurnCraft.

The release workflow runs this before a release build. It updates:

- the workspace version in Cargo.toml;
- the matching workspace package entries in Cargo.lock;
- a new dated section at the top of CHANGELOG.md.

Usage:
    python3 scripts/bump_version.py [patch|minor|major]

The resulting version is printed to stdout. The manual PDF is rebuilt separately by
scripts/build-manual.sh, because that needs WeasyPrint.
"""

from __future__ import annotations

import argparse
import datetime as dt
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def fail(message: str) -> None:
    print(f"error: {message}", file=sys.stderr)
    raise SystemExit(1)


def read_text(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except OSError as error:
        fail(f"cannot read {path}: {error}")


def current_version(cargo_toml: str) -> str:
    match = re.search(r'(?m)^version = "(\d+)\.(\d+)\.(\d+)"', cargo_toml)
    if not match:
        fail("could not find the workspace version in Cargo.toml")
    return f"{match.group(1)}.{match.group(2)}.{match.group(3)}"


def next_version(version: str, part: str) -> str:
    major, minor, patch = (int(value) for value in version.split("."))
    if part == "major":
        return f"{major + 1}.0.0"
    if part == "minor":
        return f"{major}.{minor + 1}.0"
    return f"{major}.{minor}.{patch + 1}"


def workspace_packages() -> set[str]:
    names: set[str] = set()
    for manifest in sorted((ROOT / "crates").glob("*/Cargo.toml")):
        text = read_text(manifest)
        section = re.search(r"(?ms)^\[package\]\s*(.*?)(?=^\[|\Z)", text)
        if section:
            name = re.search(r'(?m)^name = "([^"]+)"', section.group(1))
            if name:
                names.add(name.group(1))
    if not names:
        fail("could not find any workspace packages under crates/")
    return names


def update_lock(lock: str, names: set[str], old: str, new: str) -> str:
    lines = lock.splitlines(keepends=True)
    in_package = False
    package: str | None = None
    changed = 0
    for index, line in enumerate(lines):
        stripped = line.strip()
        if stripped == "[[package]]":
            in_package = True
            package = None
            continue
        if not in_package:
            continue
        name_match = re.fullmatch(r'name = "([^"]+)"\s*', stripped)
        if name_match and package is None:
            package = name_match.group(1)
            continue
        if package in names and re.fullmatch(rf'version = "{re.escape(old)}"\s*', stripped):
            indent = line[: len(line) - len(line.lstrip())]
            newline = "\n" if line.endswith("\n") else ""
            lines[index] = f'{indent}version = "{new}"{newline}'
            changed += 1
            package = None
    if changed == 0:
        fail(f"could not update {old} in Cargo.lock for the workspace packages")
    return "".join(lines)


def update_changelog(text: str, new: str) -> str:
    marker = f"## [{new}]"
    if marker in text:
        return text
    entry = (
        f"## [{new}] — {dt.date.today().isoformat()}\n\n"
        "### Changed\n\n"
        "- Automated release build. See the GitHub release notes for the changes in this version.\n\n"
    )
    first_section = re.search(r"(?m)^## \[", text)
    if first_section:
        index = first_section.start()
        return text[:index] + entry + text[index:]
    return text.rstrip() + "\n\n" + entry


def main() -> None:
    parser = argparse.ArgumentParser(description="Bump the BurnCraft workspace version.")
    parser.add_argument("part", choices=("patch", "minor", "major"), nargs="?", default="patch")
    parser.add_argument("--dry-run", action="store_true", help="print the next version without writing files")
    args = parser.parse_args()

    cargo_path = ROOT / "Cargo.toml"
    lock_path = ROOT / "Cargo.lock"
    changelog_path = ROOT / "CHANGELOG.md"

    cargo = read_text(cargo_path)
    old = current_version(cargo)
    new = next_version(old, args.part)
    if args.dry_run:
        print(new)
        return

    cargo = re.sub(
        rf'(?m)^version = "{re.escape(old)}"',
        f'version = "{new}"',
        cargo,
        count=1,
    )

    lock = read_text(lock_path)
    names = workspace_packages()
    lock = update_lock(lock, names, old, new)

    changelog = update_changelog(read_text(changelog_path), new)

    cargo_path.write_text(cargo, encoding="utf-8")
    lock_path.write_text(lock, encoding="utf-8")
    changelog_path.write_text(changelog, encoding="utf-8")
    print(new)


if __name__ == "__main__":
    main()
