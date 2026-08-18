// Phase 3: Multi-tab support — Tab + TabBar data model.

use std::time::Instant;
use uuid::Uuid;
use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2, ICoreWebView2Controller};

pub struct Tab {
    pub id: Uuid,
    pub title: String,
    pub url: String,
    pub controller: Option<ICoreWebView2Controller>,
    pub webview: Option<ICoreWebView2>,
    pub is_loading: bool,
    pub favicon_hbm: isize, // HBITMAP; 0 = none
    /// True once `navigate_webview` has been called for this tab's controller.
    /// Background tabs may have their navigation throttled by WebView2 when
    /// SetIsVisible(false) is set immediately; this flag lets select_tab detect
    /// that situation and re-trigger navigation when the tab is first shown.
    pub navigated: bool,
    /// 0.0..1.0 fake progress driven by an easing curve in TIMER_SPINNER.
    /// 0.0 means no bar is rendered. WebView2 has no native progress event,
    /// so we shoot up fast then asymptote toward 0.85 until NavigationCompleted.
    pub load_progress: f32,
    /// When set, the timer will reset load_progress to 0.0 once Instant::now() passes.
    /// Used to keep the full bar visible briefly after NavigationCompleted.
    pub load_progress_clear_at: Option<Instant>,
}

impl Tab {
    pub fn new(url: &str) -> Self {
        Tab {
            id: Uuid::new_v4(),
            title: "New Tab".into(),
            url: url.to_string(),
            controller: None,
            webview: None,
            is_loading: false,
            favicon_hbm: 0,
            navigated: false,
            load_progress: 0.0,
            load_progress_clear_at: None,
        }
    }
}

pub struct TabBar {
    pub tabs: Vec<Tab>,
    pub active: usize,
}

impl TabBar {
    pub fn new() -> Self {
        TabBar { tabs: Vec::new(), active: 0 }
    }

    /// Add a new tab (without a controller yet) and return its index.
    pub fn new_tab(&mut self, url: &str) -> usize {
        self.tabs.push(Tab::new(url));
        let idx = self.tabs.len() - 1;
        self.active = idx;
        idx
    }

    /// Add a new tab without changing the active tab. Inserts immediately after the
    /// current active tab so the tab strip stays in browsing order.
    /// Returns the new tab's index.
    pub fn new_tab_background(&mut self, url: &str) -> usize {
        let insert_at = (self.active + 1).min(self.tabs.len());
        self.tabs.insert(insert_at, Tab::new(url));
        insert_at
    }

    /// Close the tab at `idx`. Closes the WebView2 controller if present.
    /// Returns the new active index (clamped), or None if no tabs remain.
    pub fn close_tab(&mut self, idx: usize) -> Option<usize> {
        if idx >= self.tabs.len() {
            return if self.tabs.is_empty() { None } else { Some(self.active) };
        }
        let tab = self.tabs.remove(idx);
        if let Some(ctrl) = tab.controller {
            unsafe { let _ = ctrl.Close(); }
        }
        if self.tabs.is_empty() {
            return None;
        }
        // Clamp active to valid range.
        if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        }
        Some(self.active)
    }

    /// Remove the tab at `idx` WITHOUT closing its controller (for tear-off).
    /// Returns the new active index, or None if no tabs remain.
    pub fn remove_tab_no_close(&mut self, idx: usize) -> Option<usize> {
        if idx >= self.tabs.len() {
            return if self.tabs.is_empty() { None } else { Some(self.active) };
        }
        self.tabs.remove(idx);
        if self.tabs.is_empty() {
            return None;
        }
        if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        }
        Some(self.active)
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.get(self.active)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        self.tabs.get_mut(self.active)
    }
}
