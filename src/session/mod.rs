use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

// URLs that carry no meaningful session state and should never be persisted.
const FILTERED_URLS: &[&str] = &["about:blank", "monsterbrowser://settings"];

#[derive(Serialize, Deserialize)]
struct SessionData {
    urls: Vec<String>,
    active: usize,
}

/// Returns the path to the session file for the given profile.
/// `%APPDATA%\MonsterBrowser\profiles\{uuid}\session.json`
fn session_path(profile_id: Uuid) -> Option<PathBuf> {
    let appdata = std::env::var("APPDATA").ok()?;
    let mut path = PathBuf::from(appdata);
    path.push("MonsterBrowser");
    path.push("profiles");
    path.push(profile_id.to_string());
    path.push("session.json");
    Some(path)
}

/// Save the current session for a profile.
/// `urls`: list of tab URLs (in order).
/// `active`: index of the active tab.
///
/// Filters out `about:blank` and `monsterbrowser://settings` before saving.
/// Creates directories as needed. Errors are silently swallowed.
pub fn save(profile_id: Uuid, urls: &[String], active: usize) {
    let path = match session_path(profile_id) {
        Some(p) => p,
        None => return,
    };

    // Filter ephemeral / internal URLs.
    let filtered: Vec<String> = urls
        .iter()
        .filter(|u| !FILTERED_URLS.contains(&u.as_str()))
        .cloned()
        .collect();

    if filtered.is_empty() {
        // Nothing worth saving — remove stale file if present.
        let _ = std::fs::remove_file(&path);
        return;
    }

    // Clamp active index to the filtered slice length so the JSON is always valid.
    let clamped_active = if active < filtered.len() { active } else { 0 };

    let data = SessionData {
        urls: filtered,
        active: clamped_active,
    };

    let json = match serde_json::to_string_pretty(&data) {
        Ok(j) => j,
        Err(_) => return,
    };

    // Ensure parent directories exist.
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let _ = std::fs::write(&path, json);
}

/// Load the saved session for a profile.
/// Returns `Some((urls, active_index))`, or `None` if no session exists,
/// the file is invalid JSON, or the URL list is empty.
pub fn load(profile_id: Uuid) -> Option<(Vec<String>, usize)> {
    let path = session_path(profile_id)?;

    let bytes = std::fs::read(&path).ok()?;
    let data: SessionData = serde_json::from_slice(&bytes).ok()?;

    if data.urls.is_empty() {
        return None;
    }

    // Guard against an out-of-bounds active index written by an older version.
    let active = if data.active < data.urls.len() {
        data.active
    } else {
        0
    };

    Some((data.urls, active))
}

/// Clear the saved session for a profile (e.g. after a normal close that
/// should not trigger restore on next launch). Errors are silently ignored.
pub fn clear(profile_id: Uuid) {
    if let Some(path) = session_path(profile_id) {
        let _ = std::fs::remove_file(path);
    }
}
