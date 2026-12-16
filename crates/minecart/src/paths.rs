//! Where the game reads and writes files. A dev build run from the checkout uses the repo
//! (so panes find the notes where they always did); a shipped exe uses the folder it sits in,
//! so a friend's F8 notes and tuning land beside the exe and can be sent back. A macOS `.app`
//! reads its mappings from `Contents/Resources` and writes to Application Support, because
//! the bundle must stay untouched and its folder is read-only while it is quarantined.

use std::path::{Path, PathBuf};

/// The repo root at compile time, used when it still exists at run time (a dev build).
const REPO_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// The folder everything else hangs off: `MINECART_ROOT` if set, else Application Support for
/// a macOS `.app`, else the checkout this exe was built from if it is still there, else the
/// exe's own folder.
pub fn root() -> PathBuf {
    if let Ok(dir) = std::env::var("MINECART_ROOT") {
        return PathBuf::from(dir);
    }
    if bundle_resources().is_some() {
        if let Some(home) = std::env::var_os("HOME") {
            return Path::new(&home)
                .join("Library")
                .join("Application Support")
                .join("Runaway Minecart");
        }
    }
    let repo = PathBuf::from(REPO_ROOT);
    if repo.join("Cargo.toml").is_file() {
        return repo;
    }
    exe_dir().unwrap_or_else(|| PathBuf::from("."))
}

fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
}

/// `Contents/Resources` when the exe runs from `<name>.app/Contents/MacOS`.
fn bundle_resources() -> Option<PathBuf> {
    let macos = exe_dir()?;
    let contents = macos.parent()?;
    let in_bundle = macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && contents.parent()?.extension()? == "app";
    in_bundle.then(|| contents.join("Resources"))
}

pub fn gamepad_mappings() -> PathBuf {
    if std::env::var_os("MINECART_ROOT").is_none() {
        if let Some(res) = bundle_resources() {
            return res.join("gamepad_mappings.txt");
        }
    }
    root().join("assets").join("gamepad_mappings.txt")
}

/// Play-test sessions (F8 notes, screenshots, the log).
pub fn notes_root() -> PathBuf {
    root().join("notes").join("playtest")
}

/// Where "Copy tuning" writes.
pub fn tuning_file() -> PathBuf {
    root().join("notes").join("tuning").join("latest.toml")
}

/// Player settings that persist between runs (the HUD toggle, F1).
pub fn settings_file() -> PathBuf {
    root().join("notes").join("settings.txt")
}

/// Raw pad events, for a pane to read after a run.
pub fn pad_log() -> PathBuf {
    root().join("target").join("pad-events.log")
}
