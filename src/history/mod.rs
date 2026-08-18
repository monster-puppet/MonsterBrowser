// History module: SQLite-backed URL history with prefix-based autocomplete.

#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    pub visit_count: i64,
    pub last_visit: i64, // Unix seconds
}

pub struct HistoryStore {
    conn: rusqlite::Connection,
}

impl HistoryStore {
    /// Open (or create) history.db in the given profile directory.
    pub fn open(profile_dir: &std::path::Path) -> rusqlite::Result<Self> {
        let path = profile_dir.join("history.db");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = rusqlite::Connection::open(&path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS history (
                url         TEXT PRIMARY KEY,
                title       TEXT NOT NULL DEFAULT '',
                visit_count INTEGER NOT NULL DEFAULT 1,
                last_visit  INTEGER NOT NULL DEFAULT 0
            );
            CREATE INDEX IF NOT EXISTS idx_history_visits ON history(visit_count DESC);
            CREATE INDEX IF NOT EXISTS idx_history_url ON history(url);",
        )?;
        Ok(HistoryStore { conn })
    }

    /// Record a navigation. Upserts: increments visit_count, updates last_visit and title.
    pub fn record(&mut self, url: &str, title: &str) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;

        let _ = self.conn.execute(
            "INSERT INTO history (url, title, visit_count, last_visit)
             VALUES (?1, ?2, 1, ?3)
             ON CONFLICT(url) DO UPDATE SET
                 title       = excluded.title,
                 visit_count = visit_count + 1,
                 last_visit  = excluded.last_visit",
            rusqlite::params![url, title, now],
        );
    }

    /// Return up to 8 URLs matching the typed text (ordered by visit_count desc).
    /// Prefix matches (url/title starts with the text) are ranked above contains matches.
    pub fn search(&self, text: &str) -> Vec<String> {
        let prefix_pat  = format!("{}%", text);
        let contains_pat = format!("%{}%", text);
        let mut stmt = match self.conn.prepare(
            "SELECT url FROM history
             WHERE url LIKE ?2 OR title LIKE ?2
             ORDER BY
               CASE WHEN url LIKE ?1 OR title LIKE ?1 THEN 0 ELSE 1 END,
               visit_count DESC
             LIMIT 8",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(rusqlite::params![prefix_pat, contains_pat], |row| row.get(0));
        match rows {
            Ok(iter) => iter.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    /// Return the last `limit` visited URLs for history browsing.
    pub fn recent(&self, limit: usize) -> Vec<HistoryEntry> {
        let mut stmt = match self.conn.prepare(
            "SELECT url, title, visit_count, last_visit
             FROM history
             ORDER BY last_visit DESC
             LIMIT ?1",
        ) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(rusqlite::params![limit as i64], |row| {
            Ok(HistoryEntry {
                url: row.get(0)?,
                title: row.get(1)?,
                visit_count: row.get(2)?,
                last_visit: row.get(3)?,
            })
        });
        match rows {
            Ok(iter) => iter.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }
}
