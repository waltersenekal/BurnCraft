#!/usr/bin/env python3
"""Package a built BurnCraft release for Windows, Linux or macOS.

Examples:
    python3 scripts/package.py --platform linux --version 0.2.2 --binary target/release/burncraft
    python3 scripts/package.py --platform windows --version 0.2.2 --binary target/release/burncraft.exe
    python3 scripts/package.py --platform macos --version 0.2.2 --app target/release/BurnCraft.app

The archive is written to dist/ and contains the program, the PDF manual, README, changelog,
license, notices and a BUILD-INFO.txt. The macOS app is kept as a signed .app bundle.
"""

from __future__ import annotations

import argparse
import datetime as dt
import os
import shutil
import subprocess
import sys
import tarfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
COMMON_FILES = ("README.md", "CHANGELOG.md", "LICENSE", "NOTICE")
MANUAL = Path("docs/manual/BurnCraft-User-Manual.pdf")


def fail(message: str) -> None:
    print(f"error: {message}", file=sys.stderr)
    raise SystemExit(1)


def git(root: Path, args: list[str]) -> str:
    try:
        result = subprocess.run(
            ["git", "-C", str(root), *args],
            check=True,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
        )
        return result.stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return ""


def build_info(version: str, target: str, root: Path) -> str:
    lines = [
        f"BurnCraft {version}",
        "",
        f"Built:   {dt.datetime.now(dt.timezone.utc).strftime('%Y-%m-%d %H:%M UTC')}",
        f"Target:  {target}",
    ]
    source = git(root, ["remote", "get-url", "origin"])
    branch = os.environ.get("SOURCE_BRANCH") or git(root, ["rev-parse", "--abbrev-ref", "HEAD"])
    commit = git(root, ["rev-parse", "--short=12", "HEAD"])
    if source:
        lines.append(f"Source:  {source}{f' (branch {branch})' if branch else ''}")
    if commit:
        changed = git(root, ["status", "--porcelain", "--untracked-files=no"])
        lines.append(f"Commit:  {commit}{'-dirty' if changed else ''}")
    rust = ""
    try:
        rust = subprocess.run(
            ["rustc", "--version"], check=True, text=True, stdout=subprocess.PIPE
        ).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        pass
    if rust:
        lines.append(f"Rust:    {rust}")
    lines += [
        "",
        "This is an unofficial build from the waltersenekal fork.",
        "Original project: https://github.com/DnG-Crafts/BurnCraft",
        "The illustrated user manual is BurnCraft-User-Manual.pdf.",
        "",
    ]
    return "\n".join(lines)


def stage_common(stage: Path, root: Path, version: str, target: str) -> None:
    for name in COMMON_FILES:
        source = root / name
        if not source.is_file():
            fail(f"missing release file: {source}")
        shutil.copy2(source, stage / name)
    manual = root / MANUAL
    if not manual.is_file():
        fail(f"missing release file: {manual}")
    shutil.copy2(manual, stage / manual.name)
    (stage / "BUILD-INFO.txt").write_text(build_info(version, target, root), encoding="utf-8")


def write_zip(stage: Path, archive: Path) -> None:
    with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as bundle:
        for path in sorted(stage.rglob("*")):
            if path.is_file():
                bundle.write(path, Path(stage.name) / path.relative_to(stage))
            elif path.is_dir():
                info = zipfile.ZipInfo(str(Path(stage.name) / path.relative_to(stage)) + "/")
                info.external_attr = (0o40755 << 16) | 0x10
                bundle.writestr(info, "")


def write_tar(stage: Path, archive: Path) -> None:
    with tarfile.open(archive, "w:gz") as bundle:
        bundle.add(stage, arcname=stage.name, recursive=True)


def main() -> None:
    parser = argparse.ArgumentParser(description="Package a built BurnCraft release.")
    parser.add_argument("--platform", choices=("windows", "linux", "macos"), required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--binary", help="path to the built burncraft binary")
    parser.add_argument("--app", help="path to the built BurnCraft.app (macOS)")
    parser.add_argument("--output-dir", default="dist")
    parser.add_argument("--source-root", default=str(ROOT))
    args = parser.parse_args()

    root = Path(args.source_root).resolve()
    output = (root / args.output_dir).resolve() if not Path(args.output_dir).is_absolute() else Path(args.output_dir)
    label = {
        "windows": "windows-x86_64",
        "linux": "linux-x86_64",
        "macos": "macos-universal",
    }[args.platform]
    target = {
        "windows": "Windows 10/11 x86_64",
        "linux": "Linux x86_64",
        "macos": "macOS universal (Apple silicon and Intel)",
    }[args.platform]
    name = f"BurnCraft-{args.version}-{label}"
    stage = output / name
    archive = output / (name + (".zip" if args.platform in ("windows", "macos") else ".tar.gz"))

    shutil.rmtree(stage, ignore_errors=True)
    archive.unlink(missing_ok=True)
    stage.mkdir(parents=True)
    stage_common(stage, root, args.version, target)

    if args.platform == "macos":
        if not args.app:
            fail("--app is required for a macOS package")
        app = Path(args.app)
        if not app.is_dir():
            fail(f"macOS app bundle not found: {app}")
        shutil.copytree(app, stage / app.name, symlinks=True)
    else:
        if not args.binary:
            fail("--binary is required for a Windows or Linux package")
        binary = Path(args.binary)
        if not binary.is_file():
            fail(f"binary not found: {binary}")
        destination = stage / ("burncraft.exe" if args.platform == "windows" else "burncraft")
        shutil.copy2(binary, destination)
        if args.platform == "linux":
            destination.chmod(0o755)

    if args.platform in ("windows", "macos"):
        write_zip(stage, archive)
    else:
        write_tar(stage, archive)

    shutil.rmtree(stage, ignore_errors=True)
    print(archive)


if __name__ == "__main__":
    main()
