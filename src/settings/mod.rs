// App-wide and per-profile settings, persisted as JSON.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Copy)]
#[serde(rename_all = "snake_case")]
pub enum TabPosition {
    Top,
    Side,
}

impl Default for TabPosition {
    fn default() -> Self {
        TabPosition::Top
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub tab_position: TabPosition,
    pub show_bookmark_bar: bool,
    pub active_profile_id: Option<String>,
    #[serde(default = "default_search_engine")]
    pub search_engine: String,
    #[serde(default = "default_startup_mode")]
    pub startup_mode: String,
    /// Width of the side tab bar in pixels. User-resizable via drag handle
    /// on the bar's right edge. Clamped to [120, 360] at apply-time.
    #[serde(default = "default_side_tab_w")]
    pub side_tab_w: i32,
}

fn default_search_engine() -> String {
    "google".to_string()
}

fn default_startup_mode() -> String {
    "ntp".to_string()
}

fn default_side_tab_w() -> i32 { 180 }

impl Default for AppSettings {
    fn default() -> Self {
        AppSettings {
            tab_position: TabPosition::default(),
            show_bookmark_bar: true,
            active_profile_id: None,
            search_engine: default_search_engine(),
            startup_mode: default_startup_mode(),
            side_tab_w: default_side_tab_w(),
        }
    }
}

fn settings_path() -> PathBuf {
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    PathBuf::from(appdata).join("MonsterBrowser").join("settings.json")
}

pub fn load() -> AppSettings {
    let path = settings_path();
    if let Ok(content) = std::fs::read_to_string(&path) {
        if let Ok(s) = serde_json::from_str::<AppSettings>(&content) {
            return s;
        }
    }
    AppSettings::default()
}

pub fn save(s: &AppSettings) {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(path, json);
    }
}
