//! Thin helpers bridging `rules` and Horizon host traits.

use mod_api::*;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

/// Lock a mutex recovering cleanly if poisoned.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Send command feedback to the invoking command source.
pub fn feedback(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}

/// Save a rendered PNG crafting tree diagram to `screenshots/ae2ct_crafting_tree_<epoch>.png`.
pub fn save_screenshot_png(base_dir: PathBuf, png_bytes: &[u8]) -> Result<PathBuf, std::io::Error> {
    let dir = base_dir.join("screenshots");
    std::fs::create_dir_all(&dir)?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut path = dir.join(format!("ae2ct_crafting_tree_{ts}.png"));
    let mut idx = 2u32;
    while path.exists() {
        path = dir.join(format!("ae2ct_crafting_tree_{ts}_{idx}.png"));
        idx += 1;
    }
    std::fs::write(&path, png_bytes)?;
    Ok(path)
}
