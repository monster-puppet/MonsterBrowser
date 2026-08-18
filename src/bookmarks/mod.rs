// Phase 5: SQLite bookmark storage, Chrome import, bookmark bar.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub url: Option<String>,
    pub item_type: String, // "url" or "folder"
    pub position: i64,
    pub date_added: i64,
}

pub struct BookmarkStore {
    conn: rusqlite::Connection,
}

impl BookmarkStore {
    /// Open (or create) the bookmarks database at `profile_data_dir/bookmarks.db`.
    pub fn open(profile_data_dir: &std::path::Path) -> rusqlite::Result<Self> {
        let path = profile_data_dir.join("bookmarks.db");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = rusqlite::Connection::open(&path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS bookmarks (
                id          TEXT PRIMARY KEY,
                parent_id   TEXT,
                title       TEXT NOT NULL,
                url         TEXT,
                item_type   TEXT NOT NULL DEFAULT 'url',
                position    INTEGER NOT NULL DEFAULT 0,
                date_added  INTEGER NOT NULL DEFAULT 0
            );",
        )?;
        // Pre-populate two root folders on first open.
        conn.execute(
            "INSERT OR IGNORE INTO bookmarks (id, parent_id, title, url, item_type, position, date_added)
             VALUES ('bookmark_bar', NULL, 'Bookmarks bar', NULL, 'folder', 0, 0);",
            [],
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO bookmarks (id, parent_id, title, url, item_type, position, date_added)
             VALUES ('other', NULL, 'Other bookmarks', NULL, 'folder', 1, 0);",
            [],
        )?;
        Ok(BookmarkStore { conn })
    }

    /// Return all items directly under the bookmark bar folder.
    pub fn list_bar(&self) -> Vec<Bookmark> {
        self.list_children("bookmark_bar")
    }

    /// Return all URL bookmarks across the entire store.
    pub fn list_all_urls(&self) -> Vec<Bookmark> {
        let mut stmt = match self.conn.prepare(
            "SELECT id, parent_id, title, url, item_type, position, date_added
             FROM bookmarks WHERE item_type = 'url'",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map([], row_to_bookmark);
        match rows {
            Ok(iter) => iter.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    /// Return all direct children of `parent_id`, ordered by position.
    pub fn list_children(&self, parent_id: &str) -> Vec<Bookmark> {
        let mut stmt = match self.conn.prepare(
            "SELECT id, parent_id, title, url, item_type, position, date_added
             FROM bookmarks WHERE parent_id = ?1 ORDER BY position",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(rusqlite::params![parent_id], row_to_bookmark);
        match rows {
            Ok(iter) => iter.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    /// Add a URL bookmark under `parent_id`.
    pub fn add_url(&mut self, parent_id: &str, title: &str, url: &str) -> rusqlite::Result<()> {
        let id = Uuid::new_v4().to_string();
        let position: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM bookmarks WHERE parent_id = ?1",
            rusqlite::params![parent_id],
            |r| r.get(0),
        ).unwrap_or(0);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        self.conn.execute(
            "INSERT INTO bookmarks (id, parent_id, title, url, item_type, position, date_added)
             VALUES (?1, ?2, ?3, ?4, 'url', ?5, ?6)",
            rusqlite::params![id, parent_id, title, url, position, now],
        )?;
        Ok(())
    }

    /// Add a folder under `parent_id`.
    pub fn add_folder(&mut self, parent_id: &str, title: &str) -> rusqlite::Result<()> {
        let id = Uuid::new_v4().to_string();
        let position: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM bookmarks WHERE parent_id = ?1",
            rusqlite::params![parent_id],
            |r| r.get(0),
        ).unwrap_or(0);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        self.conn.execute(
            "INSERT INTO bookmarks (id, parent_id, title, url, item_type, position, date_added)
             VALUES (?1, ?2, ?3, NULL, 'folder', ?4, ?5)",
            rusqlite::params![id, parent_id, title, position, now],
        )?;
        Ok(())
    }

    /// Delete a bookmark by id.
    pub fn delete(&mut self, id: &str) -> rusqlite::Result<()> {
        self.conn.execute("DELETE FROM bookmarks WHERE id = ?1", rusqlite::params![id])?;
        Ok(())
    }

    /// Delete a bookmark and, if it is a folder, all of its descendants.
    pub fn delete_recursive(&mut self, id: &str) -> rusqlite::Result<()> {
        // Collect all descendant IDs via BFS, then delete in one pass.
        let mut to_delete = vec![id.to_string()];
        let mut i = 0;
        while i < to_delete.len() {
            let parent = to_delete[i].clone();
            let children = self.list_children(&parent);
            for c in children { to_delete.push(c.id); }
            i += 1;
        }
        for del_id in &to_delete {
            self.conn.execute("DELETE FROM bookmarks WHERE id = ?1", rusqlite::params![del_id])?;
        }
        Ok(())
    }

    /// Rename a bookmark or folder.
    pub fn rename(&mut self, id: &str, new_title: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "UPDATE bookmarks SET title = ?1 WHERE id = ?2",
            rusqlite::params![new_title, id],
        )?;
        Ok(())
    }

    // Internal helper used by import_chrome.
    fn insert_raw(
        &mut self,
        id: &str,
        parent_id: &str,
        title: &str,
        url: Option<&str>,
        item_type: &str,
        position: i64,
        date_added: i64,
    ) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO bookmarks (id, parent_id, title, url, item_type, position, date_added)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![id, parent_id, title, url, item_type, position, date_added],
        )?;
        Ok(())
    }

    fn url_exists_in_parent(&self, parent_id: &str, url: &str) -> bool {
        self.conn.query_row(
            "SELECT COUNT(*) FROM bookmarks WHERE parent_id = ?1 AND url = ?2",
            rusqlite::params![parent_id, url],
            |row| row.get::<_, i64>(0),
        ).unwrap_or(0) > 0
    }

    fn folder_id_in_parent(&self, parent_id: &str, name: &str) -> Option<String> {
        self.conn.query_row(
            "SELECT id FROM bookmarks WHERE parent_id = ?1 AND title = ?2 AND item_type = 'folder' LIMIT 1",
            rusqlite::params![parent_id, name],
            |row| row.get::<_, String>(0),
        ).ok()
    }
}

fn row_to_bookmark(row: &rusqlite::Row) -> rusqlite::Result<Bookmark> {
    Ok(Bookmark {
        id: row.get(0)?,
        parent_id: row.get(1)?,
        title: row.get(2)?,
        url: row.get(3)?,
        item_type: row.get(4)?,
        position: row.get(5)?,
        date_added: row.get(6)?,
    })
}

/// Import bookmarks from Chrome or Edge into `store`.
/// Searches Chrome (stable/beta/canary), Edge, and Brave profile directories.
pub fn import_chrome(store: &mut BookmarkStore) {
    import_chrome_with_count(store);
}

/// Like `import_chrome` but returns `(found, count)`:
/// - `found`: whether a Bookmarks file was located
/// - `count`: number of bookmarks imported
pub fn import_chrome_with_count(store: &mut BookmarkStore) -> (bool, usize) {
    let local_appdata = std::env::var("LOCALAPPDATA").unwrap_or_default();
    if local_appdata.is_empty() {
        return (false, 0);
    }
    let base = std::path::PathBuf::from(&local_appdata);

    let browser_bases = [
        base.join("Google").join("Chrome").join("User Data"),
        base.join("Google").join("Chrome Beta").join("User Data"),
        base.join("Google").join("Chrome SxS").join("User Data"),
        base.join("Microsoft").join("Edge").join("User Data"),
        base.join("BraveSoftware").join("Brave-Browser").join("User Data"),
    ];

    let profile_dirs = ["Default", "Profile 1", "Profile 2", "Profile 3",
                        "Profile 4", "Profile 5", "Profile 6", "Profile 7"];

    let bm_path = browser_bases.iter()
        .flat_map(|b| profile_dirs.iter().map(move |p| b.join(p).join("Bookmarks")))
        .find(|p| p.exists());

    let bm_path = match bm_path {
        Some(p) => p,
        None => return (false, 0),
    };

    let count = import_bookmarks_file(store, &bm_path);
    (true, count)
}

/// Import bookmarks from a specific file path. Returns the number of items imported.
pub fn import_from_file(store: &mut BookmarkStore, path: &str) -> usize {
    import_bookmarks_file(store, std::path::Path::new(path))
}

fn import_bookmarks_file(store: &mut BookmarkStore, path: &std::path::Path) -> usize {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return 0,
    };

    let v: serde_json::Value = match serde_json::from_str(&content) {
        Ok(j) => j,
        Err(_) => return 0,
    };

    let roots = &v["roots"];
    let mut total = 0usize;

    for (chrome_key, our_parent) in &[("bookmark_bar", "bookmark_bar"), ("other", "other")] {
        if let Some(root_node) = roots.get(chrome_key) {
            if let Some(children) = root_node["children"].as_array() {
                total += import_chrome_children(store, children, our_parent);
            }
        }
    }

    total
}

impl BookmarkStore {
    /// Open a BookmarkStore backed by an in-memory SQLite database (for tests).
    #[cfg(test)]
    pub fn open_in_memory() -> rusqlite::Result<Self> {
        let conn = rusqlite::Connection::open_in_memory()?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS bookmarks (
                id          TEXT PRIMARY KEY,
                parent_id   TEXT,
                title       TEXT NOT NULL,
                url         TEXT,
                item_type   TEXT NOT NULL DEFAULT 'url',
                position    INTEGER NOT NULL DEFAULT 0,
                date_added  INTEGER NOT NULL DEFAULT 0
            );",
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO bookmarks (id, parent_id, title, url, item_type, position, date_added)
             VALUES ('bookmark_bar', NULL, 'Bookmarks bar', NULL, 'folder', 0, 0);",
            [],
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO bookmarks (id, parent_id, title, url, item_type, position, date_added)
             VALUES ('other', NULL, 'Other bookmarks', NULL, 'folder', 1, 0);",
            [],
        )?;
        Ok(BookmarkStore { conn })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> BookmarkStore {
        BookmarkStore::open_in_memory().expect("in-memory DB should open")
    }

    #[test]
    fn roots_exist_on_open() {
        let s = store();
        let bar = s.list_bar();
        // Bookmark bar exists but has no children yet.
        assert!(bar.is_empty());
        // list_children for 'other' should also be empty.
        let other = s.list_children("other");
        assert!(other.is_empty());
    }

    #[test]
    fn add_url_and_list_bar() {
        let mut s = store();
        s.add_url("bookmark_bar", "Rust Lang", "https://www.rust-lang.org/")
            .expect("add_url should succeed");
        let bar = s.list_bar();
        assert_eq!(bar.len(), 1);
        assert_eq!(bar[0].title, "Rust Lang");
        assert_eq!(bar[0].url.as_deref(), Some("https://www.rust-lang.org/"));
        assert_eq!(bar[0].item_type, "url");
        assert_eq!(bar[0].parent_id.as_deref(), Some("bookmark_bar"));
    }

    #[test]
    fn add_folder_and_list_children() {
        let mut s = store();
        s.add_folder("bookmark_bar", "Dev Links").expect("add_folder should succeed");
        let bar = s.list_bar();
        assert_eq!(bar.len(), 1);
        assert_eq!(bar[0].title, "Dev Links");
        assert_eq!(bar[0].item_type, "folder");
        assert!(bar[0].url.is_none());
    }

    #[test]
    fn add_url_inside_folder() {
        let mut s = store();
        s.add_folder("bookmark_bar", "Work").expect("add_folder");
        let bar = s.list_bar();
        let folder_id = bar[0].id.clone();
        s.add_url(&folder_id, "GitHub", "https://github.com/").expect("add_url inside folder");
        let children = s.list_children(&folder_id);
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].title, "GitHub");
    }

    #[test]
    fn position_increments_on_add() {
        let mut s = store();
        s.add_url("bookmark_bar", "First", "https://first.example/").unwrap();
        s.add_url("bookmark_bar", "Second", "https://second.example/").unwrap();
        s.add_url("bookmark_bar", "Third", "https://third.example/").unwrap();
        let bar = s.list_bar();
        assert_eq!(bar.len(), 3);
        assert_eq!(bar[0].position, 0);
        assert_eq!(bar[1].position, 1);
        assert_eq!(bar[2].position, 2);
    }

    #[test]
    fn rename_bookmark() {
        let mut s = store();
        s.add_url("bookmark_bar", "Old Title", "https://example.com/").unwrap();
        let bar = s.list_bar();
        let id = bar[0].id.clone();
        s.rename(&id, "New Title").expect("rename should succeed");
        let bar = s.list_bar();
        assert_eq!(bar[0].title, "New Title");
    }

    #[test]
    fn delete_single_bookmark() {
        let mut s = store();
        s.add_url("bookmark_bar", "To Delete", "https://delete.me/").unwrap();
        let bar = s.list_bar();
        assert_eq!(bar.len(), 1);
        let id = bar[0].id.clone();
        s.delete(&id).expect("delete should succeed");
        assert!(s.list_bar().is_empty());
    }

    #[test]
    fn delete_recursive_removes_folder_and_children() {
        let mut s = store();
        s.add_folder("bookmark_bar", "Top Folder").unwrap();
        let bar = s.list_bar();
        let folder_id = bar[0].id.clone();
        // Add two URLs inside the folder.
        s.add_url(&folder_id, "Child 1", "https://c1.example/").unwrap();
        s.add_url(&folder_id, "Child 2", "https://c2.example/").unwrap();
        // Verify they exist before deletion.
        assert_eq!(s.list_children(&folder_id).len(), 2);
        // Delete the folder recursively.
        s.delete_recursive(&folder_id).expect("delete_recursive should succeed");
        // Folder and children are gone.
        assert!(s.list_bar().is_empty());
        assert!(s.list_children(&folder_id).is_empty());
    }

    #[test]
    fn delete_recursive_nested() {
        let mut s = store();
        // Create a two-level deep structure.
        s.add_folder("bookmark_bar", "Root Folder").unwrap();
        let root_id = s.list_bar()[0].id.clone();
        s.add_folder(&root_id, "Sub Folder").unwrap();
        let sub_id = s.list_children(&root_id)[0].id.clone();
        s.add_url(&sub_id, "Deep Link", "https://deep.example/").unwrap();
        // Delete from the top.
        s.delete_recursive(&root_id).unwrap();
        assert!(s.list_bar().is_empty());
        assert!(s.list_children(&root_id).is_empty());
        assert!(s.list_children(&sub_id).is_empty());
    }

    #[test]
    fn list_children_returns_empty_for_unknown_parent() {
        let s = store();
        let children = s.list_children("does-not-exist");
        assert!(children.is_empty());
    }

    #[test]
    fn date_added_is_reasonable() {
        let mut s = store();
        s.add_url("bookmark_bar", "Test", "https://test.example/").unwrap();
        let bar = s.list_bar();
        // date_added should be a positive Unix timestamp (after year 2000 = 946684800).
        assert!(bar[0].date_added > 946_684_800);
    }
}

fn import_chrome_children(
    store: &mut BookmarkStore,
    children: &[serde_json::Value],
    parent_id: &str,
) -> usize {
    let mut count = 0usize;
    for (pos, node) in children.iter().enumerate() {
        let title = node["name"].as_str().unwrap_or("Untitled");
        let node_type = node["type"].as_str().unwrap_or("url");

        let date_added: i64 = node["date_added"]
            .as_str()
            .and_then(|s| s.parse::<i64>().ok())
            .map(|us| {
                let secs = us / 1_000_000;
                secs.saturating_sub(11_644_473_600i64)
            })
            .unwrap_or(0);

        if node_type == "folder" {
            let folder_id = match store.folder_id_in_parent(parent_id, title) {
                Some(existing_id) => existing_id,
                None => {
                    let new_id = Uuid::new_v4().to_string();
                    if store.insert_raw(&new_id, parent_id, title, None, "folder", pos as i64, date_added).is_ok() {
                        count += 1;
                    }
                    new_id
                }
            };
            if let Some(sub_children) = node["children"].as_array() {
                count += import_chrome_children(store, sub_children, &folder_id);
            }
        } else {
            let url = node["url"].as_str().unwrap_or("");
            if url.is_empty() || url.starts_with("javascript:") {
                continue;
            }
            if store.url_exists_in_parent(parent_id, url) {
                continue;
            }
            let id = Uuid::new_v4().to_string();
            if store.insert_raw(&id, parent_id, title, Some(url), "url", pos as i64, date_added).is_ok() {
                count += 1;
            }
        }
    }
    count
}
