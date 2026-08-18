use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SitePermission {
    pub camera: bool,
    pub microphone: bool,
    pub geolocation: bool,
    pub notifications: bool,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct PermissionStore {
    pub sites: HashMap<String, SitePermission>,
}

impl PermissionStore {
    /// Open permissions from `{profile_dir}/permissions.json`, or return Default if missing/corrupt.
    pub fn open(profile_dir: &std::path::Path) -> Self {
        let path = profile_dir.join("permissions.json");
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Ok(store) = serde_json::from_str::<PermissionStore>(&content) {
                return store;
            }
        }
        PermissionStore::default()
    }

    /// Save the permission store to `{profile_dir}/permissions.json`.
    pub fn save(&self, profile_dir: &std::path::Path) {
        let path = profile_dir.join("permissions.json");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(&path, json);
        }
    }

    /// Set a permission for a given origin and kind ("camera", "microphone", "geolocation", "notifications").
    pub fn set(&mut self, origin: &str, kind: &str, allowed: bool) {
        let entry = self.sites.entry(origin.to_string()).or_default();
        match kind {
            "camera"        => entry.camera        = allowed,
            "microphone"    => entry.microphone     = allowed,
            "geolocation"   => entry.geolocation    = allowed,
            "notifications" => entry.notifications  = allowed,
            _ => {}
        }
    }

    /// Get a stored permission for an origin and kind. Returns None if not previously stored.
    pub fn get(&self, origin: &str, kind: &str) -> Option<bool> {
        let entry = self.sites.get(origin)?;
        match kind {
            "camera"        => Some(entry.camera),
            "microphone"    => Some(entry.microphone),
            "geolocation"   => Some(entry.geolocation),
            "notifications" => Some(entry.notifications),
            _ => None,
        }
    }

    /// Remove all permissions for a given origin.
    pub fn revoke_all(&mut self, origin: &str) {
        self.sites.remove(origin);
    }
}
