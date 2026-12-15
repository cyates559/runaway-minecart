//! Where the game reads and writes files. A dev build run from the checkout uses the repo
//! (so panes find the notes where they always did); a shipped exe uses the folder it sits in,
//! so a friend's F8 notes and tuning land beside the exe and can be sent back.

use std::path::PathBuf;

/// The repo root at compile time, used when it still exists at run time (a dev build).
const REPO_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// The folder everything else hangs off: `MINECART_ROOT` if set, else the checkout this exe was
/// built from if it is still there, else the exe's own folder.
pub fn root() -> PathBuf {
    if let Ok(dir) = std::env::var("MINECART_ROOT") {
        return PathBuf::from(dir);
    }
    let repo = PathBuf::from(REPO_ROOT);
    if repo.join("Cargo.toml").is_file() {
        return repo;
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn gamepad_mappings() -> PathBuf {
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

/// Raw pad events, for a pane to read after a run.
pub fn pad_log() -> PathBuf {
    root().join("target").join("pad-events.log")
}
