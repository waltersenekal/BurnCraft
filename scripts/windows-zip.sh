#!/bin/sh
# Builds BurnCraft for 64-bit Windows and packs it into a zip.
#
#   sh scripts/windows-zip.sh
#
# It builds whatever is checked out. On Linux and macOS it cross-compiles with cargo-xwin, which
# downloads the Microsoft C runtime and Windows SDK on the first run; on Windows it uses a normal
# cargo build. The result is dist/BurnCraft-<version>-windows-x86_64.zip.
set -eu

cd "$(dirname "$0")/.."
ROOT=$(pwd -P)

TARGET=x86_64-pc-windows-msvc
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
NAME="BurnCraft-$VERSION-windows-x86_64"
STAGE="$ROOT/dist/$NAME"
ZIP="$ROOT/dist/$NAME.zip"
EXE="$ROOT/target/$TARGET/release/burncraft.exe"

die() {
    echo "error: $*" >&2
    exit 1
}

# winresource runs `llvm-rc`, but some Linux distributions install it only with a version suffix
# (`llvm-rc-21`). Without it the build still succeeds, but the .exe loses its Explorer icon.
find_llvm_rc() {
    if command -v llvm-rc >/dev/null 2>&1; then
        command -v llvm-rc
        return 0
    fi
    for _compiler in clang clang-cl; do
        command -v "$_compiler" >/dev/null 2>&1 || continue
        _rc=$("$_compiler" --print-prog-name=llvm-rc 2>/dev/null || true)
        case "$_rc" in
            /*) [ -x "$_rc" ] && { printf '%s\n' "$_rc"; return 0; } ;;
        esac
    done
    _rc=$(ls /usr/bin/llvm-rc-* /usr/lib/llvm-*/bin/llvm-rc 2>/dev/null | tail -n 1)
    [ -n "$_rc" ] && [ -x "$_rc" ] && { printf '%s\n' "$_rc"; return 0; }
    return 1
}

clean_up() {
    rm -rf "$STAGE"
}
trap clean_up EXIT
trap 'exit 1' HUP INT TERM

[ -n "$VERSION" ] || die "could not read the version from Cargo.toml."

# Record what this zip was built from when the source is a git checkout. This is only provenance:
# a source tarball without .git still builds.
SRC_REPO=
SRC_BRANCH=
COMMIT=
MARK=
if command -v git >/dev/null 2>&1 && git rev-parse --git-dir >/dev/null 2>&1; then
    SRC_REPO=$(git remote get-url origin 2>/dev/null || true)
    SRC_BRANCH=$(git symbolic-ref --short -q HEAD 2>/dev/null || true)
    COMMIT=$(git rev-parse --short=12 HEAD 2>/dev/null || true)
    if [ -n "$(git status --porcelain --untracked-files=no 2>/dev/null)" ]; then
        MARK=-dirty
        echo "note: tracked files have uncommitted changes; the zip contains them." >&2
    fi
fi

# --- Tools --------------------------------------------------------------------------------------
command -v cargo >/dev/null 2>&1 || die "cargo is not installed; install Rust from https://rustup.rs."
command -v zip >/dev/null 2>&1 || die "zip is not installed; install it, for example with 'sudo apt install zip'."

HOST=$(rustc -vV | sed -n 's/^host: //p')

# mozjpeg-sys 2.2.3 calls _BitScanForward64 without including <intrin.h>; newer clang-cl
# rejects the implicit declaration. This makes the vendored source include the header. Keep any
# CFLAGS the caller already set.
CFLAGS="${CFLAGS:-} -DHAVE_INTRIN_H"
export CFLAGS

CROSS=
if [ "$HOST" != "$TARGET" ]; then
    CROSS=1
    cargo xwin --version >/dev/null 2>&1 ||
        die "cross-compiling needs cargo-xwin; install it with 'cargo install --locked cargo-xwin'."
    if command -v rustup >/dev/null 2>&1 && ! rustup target list --installed 2>/dev/null | grep -qx "$TARGET"; then
        die "the Rust standard library for $TARGET is missing; run 'rustup target add $TARGET'."
    fi

    if [ -z "${RC_PATH:-}" ]; then
        if _rc=$(find_llvm_rc); then
            RC_PATH=$_rc
            export RC_PATH
        else
            echo "note: could not find llvm-rc; the exe will have no Explorer icon." >&2
        fi
    fi

    # cargo-xwin normally keeps the SDK in ~/.cache, which may be read-only (containers, some
    # sandboxes). Fall back to the git-ignored target directory there.
    if [ -z "${XWIN_CACHE_DIR:-}" ]; then
        CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/cargo-xwin"
        if { [ ! -e "$CACHE" ] && [ ! -w "$(dirname "$CACHE")" ]; } || { [ -e "$CACHE" ] && [ ! -w "$CACHE" ]; }; then
            CACHE="$ROOT/target/xwin-cache"
            echo "note: ${XDG_CACHE_HOME:-$HOME/.cache} is not writable; using target/xwin-cache for the Windows SDK." >&2
        fi
        XWIN_CACHE_DIR=$CACHE
        export XWIN_CACHE_DIR
    fi
fi

# --- Build --------------------------------------------------------------------------------------
echo "Building BurnCraft $VERSION for $TARGET${COMMIT:+ (at $COMMIT$MARK)}..."
if [ -n "$CROSS" ]; then
    echo "cargo-xwin downloads the Microsoft CRT and Windows SDK if they are not cached yet."
    cargo xwin build --release -p burncraft --target "$TARGET"
else
    cargo build --release -p burncraft --target "$TARGET"
fi
[ -f "$EXE" ] || die "the build finished but $EXE is missing."

# --- Package ------------------------------------------------------------------------------------
mkdir -p "$ROOT/dist"
rm -rf "$STAGE" "$ZIP"
mkdir -p "$STAGE"
cp "$EXE" "$STAGE/burncraft.exe"
cp README.md CHANGELOG.md LICENSE NOTICE "$STAGE/"
MANUAL="$ROOT/docs/manual/BurnCraft-User-Manual.pdf"
[ -f "$MANUAL" ] || die "the user manual is missing: $MANUAL"
cp "$MANUAL" "$STAGE/BurnCraft-User-Manual.pdf"

# Provenance: which source tree this zip came from, so a downloaded build can be traced back.
{
    echo "BurnCraft $VERSION"
    echo
    echo "Built:   $(date -u '+%Y-%m-%d %H:%M UTC')"
    echo "Target:  $TARGET (64-bit Windows 10 and 11)"
    if [ -n "$SRC_REPO" ]; then
        echo "Source:  $SRC_REPO${SRC_BRANCH:+ (branch $SRC_BRANCH)}"
    fi
    if [ -n "$COMMIT" ]; then
        echo "Commit:  $COMMIT$MARK"
    fi
    echo "Rust:    $(rustc --version)"
    echo
    echo "Run burncraft.exe. No installer, Rust, Visual Studio or Visual C++ Redistributable is needed."
    echo "See BurnCraft-User-Manual.pdf for the illustrated user guide."
} > "$STAGE/BUILD-INFO.txt"

echo "Packing $NAME.zip..."
if ! (cd "$ROOT/dist" && zip -qr -X "$NAME.zip" "$NAME"); then
    rm -f "$ZIP"
    die "zip could not create $ZIP."
fi
rm -rf "$STAGE"

echo
echo "Built $ZIP ($(du -h "$ZIP" | cut -f1))"
if command -v sha256sum >/dev/null 2>&1; then
    echo "SHA-256: $(sha256sum "$ZIP" | cut -d' ' -f1)"
elif command -v shasum >/dev/null 2>&1; then
    echo "SHA-256: $(shasum -a 256 "$ZIP" | cut -d' ' -f1)"
fi
echo "Package: $NAME/burncraft.exe, BurnCraft-User-Manual.pdf, README.md, CHANGELOG.md, LICENSE, NOTICE, BUILD-INFO.txt"
