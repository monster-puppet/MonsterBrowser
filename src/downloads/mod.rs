use std::time::Instant;

#[derive(Debug, Clone, PartialEq)]
pub enum DownloadState {
    InProgress,
    Paused,
    Complete,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone)]
pub struct DownloadItem {
    pub id: usize,
    pub url: String,
    pub filename: String,
    pub dest_path: String,
    pub bytes_received: u64,
    pub total_bytes: u64,
    pub state: DownloadState,
    completed_at: Option<Instant>,
}

impl DownloadItem {
    /// Returns progress as 0.0..=1.0. Returns 0.5 if total_bytes == 0.
    pub fn progress(&self) -> f64 {
        if self.total_bytes == 0 {
            0.5
        } else {
            (self.bytes_received as f64 / self.total_bytes as f64).clamp(0.0, 1.0)
        }
    }

    /// Returns a human-readable size string like "1.2 MB / 3.4 MB" or "1.2 MB".
    pub fn size_label(&self) -> String {
        fn format_bytes(bytes: u64) -> String {
            const KB: u64 = 1024;
            const MB: u64 = 1024 * KB;
            const GB: u64 = 1024 * MB;

            if bytes >= GB {
                format!("{:.1} GB", bytes as f64 / GB as f64)
            } else if bytes >= MB {
                format!("{:.1} MB", bytes as f64 / MB as f64)
            } else if bytes >= KB {
                format!("{:.1} KB", bytes as f64 / KB as f64)
            } else {
                format!("{} B", bytes)
            }
        }

        if self.total_bytes > 0 {
            format!(
                "{} / {}",
                format_bytes(self.bytes_received),
                format_bytes(self.total_bytes)
            )
        } else {
            format_bytes(self.bytes_received)
        }
    }
}

pub struct DownloadManager {
    items: Vec<DownloadItem>,
    next_id: usize,
}

impl DownloadManager {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            next_id: 1,
        }
    }

    /// Add a new download with an explicit ID (used when the ID is pre-assigned).
    pub fn add_with_id(&mut self, id: usize, url: &str, filename: &str, dest_path: &str) {
        self.items.retain(|i| i.id != id); // remove stale entry if re-adding
        let item = DownloadItem {
            id,
            url: url.to_string(),
            filename: filename.to_string(),
            dest_path: dest_path.to_string(),
            bytes_received: 0,
            total_bytes: 0,
            state: DownloadState::InProgress,
            completed_at: None,
        };
        self.items.push(item);
        if self.items.len() > 50 { self.items.remove(0); }
    }

    /// Add a new download, returns its ID.
    pub fn add(&mut self, url: &str, filename: &str, dest_path: &str) -> usize {
        let id = self.next_id;
        self.next_id += 1;

        let item = DownloadItem {
            id,
            url: url.to_string(),
            filename: filename.to_string(),
            dest_path: dest_path.to_string(),
            bytes_received: 0,
            total_bytes: 0,
            state: DownloadState::InProgress,
            completed_at: None,
        };

        self.items.push(item);

        // Keep at most 50 downloads; drop the oldest when over the limit.
        if self.items.len() > 50 {
            self.items.remove(0);
        }

        id
    }

    /// Update bytes received and optionally total bytes.
    pub fn update_progress(&mut self, id: usize, bytes_received: u64, total_bytes: u64) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.bytes_received = bytes_received;
            item.total_bytes = total_bytes;
        }
    }

    /// Mark a download as complete.
    pub fn complete(&mut self, id: usize) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.state = DownloadState::Complete;
            item.completed_at = Some(Instant::now());
        }
    }

    /// Cancel a download.
    pub fn cancel(&mut self, id: usize) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.state = DownloadState::Cancelled;
            item.completed_at = Some(Instant::now());
        }
    }

    /// Mark a download as failed.
    pub fn fail(&mut self, id: usize) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.state = DownloadState::Failed;
            item.completed_at = Some(Instant::now());
        }
    }

    /// Mark a download as paused.
    pub fn pause(&mut self, id: usize) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.state = DownloadState::Paused;
        }
    }

    /// Move a paused download back to InProgress.
    pub fn resume(&mut self, id: usize) {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            if item.state == DownloadState::Paused {
                item.state = DownloadState::InProgress;
            }
        }
    }

    /// Returns all items (both active and recent completed/failed).
    pub fn items(&self) -> &[DownloadItem] {
        &self.items
    }

    /// Returns active downloads (InProgress or Paused). Both keep the
    /// toolbar indicator visible — paused is still "in progress, waiting".
    pub fn active(&self) -> Vec<&DownloadItem> {
        self.items
            .iter()
            .filter(|i| i.state == DownloadState::InProgress || i.state == DownloadState::Paused)
            .collect()
    }

    /// Wipe the list. Called from the user-facing "Clear downloads" button.
    /// Active downloads continue in the background — we just stop tracking
    /// their UI entries. The user can always cancel from the page first.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Remove completed/cancelled/failed items older than 5 seconds.
    /// Call this periodically to clean up the list.
    /// Returns true if items were removed (caller should redraw).
    pub fn prune_finished(&mut self) -> bool {
        let threshold = std::time::Duration::from_secs(5);
        let before = self.items.len();

        self.items.retain(|item| {
            // Keep all in-progress items unconditionally.
            if item.state == DownloadState::InProgress {
                return true;
            }
            // Keep finished items that haven't expired yet.
            match item.completed_at {
                Some(at) => at.elapsed() < threshold,
                None => false, // no timestamp — shouldn't happen for finished items, but prune it
            }
        });

        self.items.len() < before
    }

    /// True if there are any active downloads.
    pub fn has_active(&self) -> bool {
        self.items
            .iter()
            .any(|i| i.state == DownloadState::InProgress)
    }
}

impl Default for DownloadManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_retrieve() {
        let mut mgr = DownloadManager::new();
        let id = mgr.add("https://example.com/file.zip", "file.zip", "C:\\Downloads\\file.zip");
        assert_eq!(id, 1);
        assert_eq!(mgr.items().len(), 1);
        assert_eq!(mgr.items()[0].filename, "file.zip");
    }

    #[test]
    fn test_progress_known_total() {
        let mut mgr = DownloadManager::new();
        let id = mgr.add("https://example.com/a", "a", "C:\\a");
        mgr.update_progress(id, 512, 1024);
        assert!((mgr.items()[0].progress() - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_progress_unknown_total() {
        let mut mgr = DownloadManager::new();
        let id = mgr.add("https://example.com/a", "a", "C:\\a");
        mgr.update_progress(id, 100, 0);
        assert!((mgr.items()[0].progress() - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_size_label_known() {
        let mut mgr = DownloadManager::new();
        let id = mgr.add("https://example.com/a", "a", "C:\\a");
        mgr.update_progress(id, 1024 * 1024, 3 * 1024 * 1024);
        let label = mgr.items()[0].size_label();
        assert_eq!(label, "1.0 MB / 3.0 MB");
    }

    #[test]
    fn test_size_label_unknown() {
        let mut mgr = DownloadManager::new();
        let id = mgr.add("https://example.com/a", "a", "C:\\a");
        mgr.update_progress(id, 2048, 0);
        let label = mgr.items()[0].size_label();
        assert_eq!(label, "2.0 KB");
    }

    #[test]
    fn test_state_transitions() {
        let mut mgr = DownloadManager::new();
        let id = mgr.add("https://example.com/a", "a", "C:\\a");
        assert!(mgr.has_active());
        mgr.complete(id);
        assert!(!mgr.has_active());
        assert_eq!(mgr.items()[0].state, DownloadState::Complete);
    }

    #[test]
    fn test_active_filter() {
        let mut mgr = DownloadManager::new();
        let id1 = mgr.add("https://example.com/a", "a", "C:\\a");
        let _id2 = mgr.add("https://example.com/b", "b", "C:\\b");
        mgr.complete(id1);
        assert_eq!(mgr.active().len(), 1);
    }

    #[test]
    fn test_prune_no_removal_fresh() {
        let mut mgr = DownloadManager::new();
        let id = mgr.add("https://example.com/a", "a", "C:\\a");
        mgr.complete(id);
        // Completed less than 5 seconds ago — should not be pruned.
        let removed = mgr.prune_finished();
        assert!(!removed);
        assert_eq!(mgr.items().len(), 1);
    }

    #[test]
    fn test_cap_at_50() {
        let mut mgr = DownloadManager::new();
        for i in 0..55 {
            mgr.add(&format!("https://example.com/{i}"), "f", "C:\\f");
        }
        assert_eq!(mgr.items().len(), 50);
    }

    #[test]
    fn test_cancel_and_fail() {
        let mut mgr = DownloadManager::new();
        let id1 = mgr.add("https://example.com/a", "a", "C:\\a");
        let id2 = mgr.add("https://example.com/b", "b", "C:\\b");
        mgr.cancel(id1);
        mgr.fail(id2);
        assert_eq!(mgr.items()[0].state, DownloadState::Cancelled);
        assert_eq!(mgr.items()[1].state, DownloadState::Failed);
        assert!(!mgr.has_active());
    }
}
