use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub email: Option<String>,
    pub color: u32,
    #[serde(default)]
    pub avatar_path: Option<String>,
}

impl Profile {
    pub fn new(name: &str) -> Self {
        static COLOR_IDX: AtomicUsize = AtomicUsize::new(1);
        const COLORS: [u32; 6] = [0x0078D4, 0xE74C3C, 0x2ECC71, 0xF39C12, 0x9B59B6, 0x1ABC9C];
        let color = COLORS[COLOR_IDX.fetch_add(1, Ordering::Relaxed) % COLORS.len()];
        Profile { id: Uuid::new_v4(), name: name.to_string(), email: None, color, avatar_path: None }
    }
}

/// Full path to WebView2 user-data folder for this profile.
pub fn data_dir(id: &Uuid) -> PathBuf {
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    PathBuf::from(appdata)
        .join("MonsterBrowser")
        .join("profiles")
        .join(id.to_string())
        .join("data")
}

#[derive(Serialize, Deserialize)]
struct ProfilesJson {
    active_id: Uuid,
    profiles: Vec<Profile>,
}

fn json_path() -> PathBuf {
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    PathBuf::from(appdata).join("MonsterBrowser").join("profiles.json")
}

/// Load profiles from disk. Creates a Default profile on first run.
pub fn load() -> (Vec<Profile>, Uuid) {
    let path = json_path();
    if let Ok(content) = std::fs::read_to_string(&path) {
        if let Ok(data) = serde_json::from_str::<ProfilesJson>(&content) {
            if !data.profiles.is_empty() {
                // Validate active_id points to an existing profile.
                let active = if data.profiles.iter().any(|p| p.id == data.active_id) {
                    data.active_id
                } else {
                    data.profiles[0].id
                };
                return (data.profiles, active);
            }
        }
    }

    // First run.
    let default = Profile {
        id: Uuid::new_v4(),
        name: "Default".to_string(),
        email: None,
        color: 0x0078D4,
        avatar_path: None,
    };
    let active = default.id;
    let profiles = vec![default];
    save(&profiles, active);
    (profiles, active)
}

pub fn save(profiles: &[Profile], active_id: Uuid) {
    let path = json_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let data = ProfilesJson { active_id, profiles: profiles.to_vec() };
    if let Ok(json) = serde_json::to_string_pretty(&data) {
        let _ = std::fs::write(path, json);
    }
}
