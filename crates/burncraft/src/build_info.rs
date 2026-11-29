//! The build's identity for the title bar and the About window.
//!
//! build.rs fills these from Git at compile time. A source archive without Git keeps the
//! "unknown" fallbacks instead of failing to build.

/// The package version from Cargo.toml.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The branch this binary was compiled from.
pub const BRANCH: &str = env!("BURNCRAFT_GIT_BRANCH");
/// The short commit hash, with "+dirty" when the tree had uncommitted changes.
pub const COMMIT: &str = env!("BURNCRAFT_GIT_COMMIT");
/// Whether this is a fork build rather than one from the original project.
pub const UNOFFICIAL: bool = env!("BURNCRAFT_UNOFFICIAL").as_bytes()[0] == b'1';

/// This fork of BurnCraft.
pub const FORK_URL: &str = "https://github.com/waltersenekal/BurnCraft";
/// The original project, where the code and its history come from.
pub const ORIGINAL_URL: &str = "https://github.com/DnG-Crafts/BurnCraft.git";

/// The version shown in the menu bar, e.g. "BurnCraft 0.2.1 (unofficial)".
pub fn version_label() -> String {
    if UNOFFICIAL {
        format!("BurnCraft {VERSION} (unofficial)")
    } else {
        format!("BurnCraft {VERSION}")
    }
}
