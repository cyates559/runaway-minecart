//! Player settings that persist between runs: `paths::settings_file`, one `key = value` line
//! each, hand-parsed like the tuning TOML (no serde in the game for this). Today the HUD
//! toggle (F1) and the display mode (F11 / the pause menu).

use std::path::PathBuf;

fn path() -> PathBuf {
    crate::paths::settings_file()
}

/// The stored value of `key`, trimmed, if any.
pub fn get(key: &str) -> Option<String> {
    let text = std::fs::read_to_string(path()).ok()?;
    text.lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim() == key)
        .map(|(_, v)| v.trim().to_string())
}

/// Store `key = value`, replacing an earlier line for the key and keeping the others.
pub fn set(key: &str, value: &str) {
    let path = path();
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<String> = old
        .lines()
        .filter(|l| l.split_once('=').is_none_or(|(k, _)| k.trim() != key))
        .map(str::to_string)
        .collect();
    lines.push(format!("{key} = {value}"));
    let text = lines.join("\n") + "\n";
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(&path, text) {
        bevy::log::warn!("could not save {}: {e}", path.display());
    }
}
