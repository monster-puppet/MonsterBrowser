use winreg::{enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE}, RegKey};

const CHROME_POLICY_PATH: &str = "SOFTWARE\\Policies\\Google\\Chrome";

#[derive(Debug, Default, Clone)]
pub struct PolicySet {
    pub new_tab_page: Option<String>,
    pub homepage: Option<String>,
    pub restore_on_startup: Option<u32>,
    pub restore_urls: Vec<String>,
    pub forced_extensions: Vec<String>,
    pub bookmark_bar_enabled: Option<bool>,
    pub browser_signin: Option<u32>,
}

impl PolicySet {
    pub fn load() -> Self {
        let mut p = PolicySet::default();

        // Try HKLM first (machine policy), then HKCU (user policy).
        // HKLM takes precedence — write HKCU values only if HKLM didn't set them.
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok(key) = hklm.open_subkey(CHROME_POLICY_PATH) {
            read_into(&key, &mut p);
        }

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(key) = hkcu.open_subkey(CHROME_POLICY_PATH) {
            read_into_fallback(&key, &mut p);
        }

        p
    }
}

/// Overwrite every field from `key`.
fn read_into(key: &RegKey, p: &mut PolicySet) {
    if let Ok(v) = key.get_value::<String, _>("NewTabPageLocation") {
        if !v.is_empty() { p.new_tab_page = Some(v); }
    }
    if let Ok(v) = key.get_value::<String, _>("HomepageLocation") {
        if !v.is_empty() { p.homepage = Some(v); }
    }
    if let Ok(v) = key.get_value::<u32, _>("RestoreOnStartup") {
        p.restore_on_startup = Some(v);
    }
    if let Ok(v) = key.get_value::<u32, _>("BookmarkBarEnabled") {
        p.bookmark_bar_enabled = Some(v != 0);
    }
    if let Ok(v) = key.get_value::<u32, _>("BrowserSignin") {
        p.browser_signin = Some(v);
    }
    if let Ok(sub) = key.open_subkey("RestoreOnStartupURLs") {
        for i in 1u32.. {
            match sub.get_value::<String, _>(i.to_string()) {
                Ok(url) => p.restore_urls.push(url),
                Err(_) => break,
            }
        }
    }
    if let Ok(sub) = key.open_subkey("ExtensionInstallForcelist") {
        for i in 1u32.. {
            match sub.get_value::<String, _>(i.to_string()) {
                Ok(ext) => p.forced_extensions.push(ext),
                Err(_) => break,
            }
        }
    }
}

/// Only fill in fields that are still None/empty (HKCU fallback).
fn read_into_fallback(key: &RegKey, p: &mut PolicySet) {
    if p.new_tab_page.is_none() {
        if let Ok(v) = key.get_value::<String, _>("NewTabPageLocation") {
            if !v.is_empty() { p.new_tab_page = Some(v); }
        }
    }
    if p.homepage.is_none() {
        if let Ok(v) = key.get_value::<String, _>("HomepageLocation") {
            if !v.is_empty() { p.homepage = Some(v); }
        }
    }
    if p.restore_on_startup.is_none() {
        if let Ok(v) = key.get_value::<u32, _>("RestoreOnStartup") {
            p.restore_on_startup = Some(v);
        }
    }
    if p.bookmark_bar_enabled.is_none() {
        if let Ok(v) = key.get_value::<u32, _>("BookmarkBarEnabled") {
            p.bookmark_bar_enabled = Some(v != 0);
        }
    }
}
