//! Embeds the EtchRay icon and embeds it in the Windows executable.
//!
//! The artwork lives in `assets/brand/etchray.svg` and is rendered to
//! `assets/icons/icon-<size>.png` by `scripts/render-icon.sh`. This script copies those PNGs
//! into OUT_DIR: `etchray.ico` (all sizes), `icon-256.rgba` (window icon) and one
//! `icon-<size>.png` per size in `DESKTOP_SIZES`, which the Linux desktop installer in
//! src/desktop.rs embeds and writes into the icon theme (the 256 px one doubles as the preview
//! image).

use std::path::{Path, PathBuf};
use std::process::Command;

const ICO_SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 256];

/// Icon sizes for the Linux icon theme, in pixels. src/desktop.rs embeds one PNG per entry, so
/// this list and its `ICONS` have to agree: a missing PNG there fails that file's build.
const DESKTOP_SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

/// The branch, commit and remote of the source this binary is built from. They feed the About
/// window, so a build says exactly which repository and revision it came from.
fn build_identity() {
    println!("cargo:rerun-if-env-changed=ETCHRAY_BUILD_BRANCH");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let git = |args: &[&str]| -> Option<String> {
        let output = Command::new("git").arg("-C").arg(&root).args(args).output().ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        (!text.is_empty()).then_some(text)
    };
    let branch = std::env::var("ETCHRAY_BUILD_BRANCH")
        .ok()
        .filter(|branch| !branch.trim().is_empty())
        .or_else(|| git(&["rev-parse", "--abbrev-ref", "HEAD"]))
        .unwrap_or_else(|| "unknown".into());
    let mut commit = git(&["rev-parse", "--short", "HEAD"]).unwrap_or_else(|| "unknown".into());
    if git(&["status", "--porcelain"]).is_some_and(|changes| !changes.is_empty()) {
        commit.push_str("+dirty");
    }
    let origin = git(&["config", "--get", "remote.origin.url"]).unwrap_or_else(|| "unknown".into());
    let official = matches!(
        origin.trim_end_matches(".git"),
        "https://github.com/waltersenekal/EtchRay" | "git@github.com:waltersenekal/EtchRay"
    );
    println!("cargo:rustc-env=ETCHRAY_GIT_BRANCH={branch}");
    println!("cargo:rustc-env=ETCHRAY_GIT_COMMIT={commit}");
    println!("cargo:rustc-env=ETCHRAY_GIT_ORIGIN={origin}");
    println!("cargo:rustc-env=ETCHRAY_UNOFFICIAL={}", u8::from(!official));
    // Refresh the identity when the checked-out branch or commit changes. Changes elsewhere in
    // the tree set "+dirty" through the next normal rebuild.
    let head = root.join(".git/HEAD");
    if head.exists() {
        println!("cargo:rerun-if-changed={}", head.display());
    }
    let reference = root.join(".git/refs/heads").join(&branch);
    if reference.exists() {
        println!("cargo:rerun-if-changed={}", reference.display());
    }
    let packed = root.join(".git/packed-refs");
    if packed.exists() {
        println!("cargo:rerun-if-changed={}", packed.display());
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/icons");
    build_identity();
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let icons = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/icons");

    let icon = |size: u32| -> Vec<u8> {
        let path = icons.join(format!("icon-{size}.png"));
        std::fs::read(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e} (run scripts/render-icon.sh)", path.display()))
    };

    let mut frames = Vec::new();
    for size in ICO_SIZES {
        frames.push(
            image::codecs::ico::IcoFrame::with_encoded(icon(size), size, size, image::ExtendedColorType::Rgba8)
                .expect("icon frame"),
        );
    }
    let ico_path = out.join("etchray.ico");
    let file = std::fs::File::create(&ico_path).expect("create icon");
    image::codecs::ico::IcoEncoder::new(file).encode_images(&frames).expect("write icon");

    for size in DESKTOP_SIZES {
        std::fs::write(out.join(format!("icon-{size}.png")), icon(size)).expect("write icon png");
    }

    // Straight (non-premultiplied) RGBA for the window icon.
    let big = image::load_from_memory(&icon(256)).expect("decode 256 px icon").to_rgba8();
    std::fs::write(out.join("icon-256.rgba"), big.as_raw()).expect("write rgba");

    // The camera uses Windows Media Foundation, which "N" editions of Windows don't have. Load it
    // only when the camera is used, so EtchRay still starts there (the camera says it's missing).
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        for dll in ["mf.dll", "mfplat.dll", "mfreadwrite.dll"] {
            println!("cargo:rustc-link-arg-bins=/DELAYLOAD:{dll}");
        }
        println!("cargo:rustc-link-arg-bins=delayimp.lib");
        // An 8 MB main-thread stack (Windows' default is 1 MB). Running out of stack ends a
        // program instantly with no message, so leave plenty of room.
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
    }

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico_path.to_str().unwrap());
        res.set("FileDescription", "EtchRay laser software");
        res.set("ProductName", "EtchRay");
        if let Err(e) = res.compile() {
            // Not fatal: the app still builds, just without the Explorer icon.
            println!("cargo:warning=could not embed the icon: {e}");
        }
    }
}
