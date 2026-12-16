//! Key/value settings (JSON) and update history.
use super::{now, Db};
use crate::error::AppResult;
use crate::models::UpdateEntry;
use rusqlite::{params, OptionalExtension};

impl Db {
    pub fn get_setting_raw(&self, key: &str) -> AppResult<Option<String>> {
        Ok(self.conn().query_row("SELECT value FROM settings WHERE key=?1", [key], |r| r.get(0)).optional()?)
    }

    pub fn set_setting_raw(&self, key: &str, value: &str) -> AppResult<()> {
        self.conn().execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_update_history(&self, kind: &str, source: Option<&str>, version: Option<&str>, summary: &str,
        added: i64, updated: i64, skipped: i64, flagged: i64) -> AppResult<()> {
        self.conn().execute(
            "INSERT INTO update_history (kind, source, version, summary, added, updated, skipped, flagged, at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![kind, source, version, summary, added, updated, skipped, flagged, now()],
        )?;
        Ok(())
    }

    pub fn update_history(&self, limit: i64) -> AppResult<Vec<UpdateEntry>> {
        let c = self.conn();
        let mut st = c.prepare(
            "SELECT id, kind, source, version, summary, added, updated, skipped, flagged, at
             FROM update_history ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = st.query_map([limit], |r| {
            Ok(UpdateEntry {
                id: r.get(0)?,
                kind: r.get(1)?,
                source: r.get(2)?,
                version: r.get(3)?,
                summary: r.get(4)?,
                added: r.get(5)?,
                updated: r.get(6)?,
                skipped: r.get(7)?,
                flagged: r.get(8)?,
                at: r.get(9)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}
