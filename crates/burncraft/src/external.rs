//! Link to the public boxes.py box generator.
//!
//! boxes.py is a separate project by Florian Festi and contributors, licensed GPL-3.0-or-later.
//! BurnCraft is not affiliated with it; the External Tools menu simply opens its public site.

use std::process::Command;

/// The public box generator.
pub const BOXES_SITE: &str = "https://boxes.hackerspace-bamberg.de/";

/// Opens a URL in the user's default browser.
pub fn open_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}
