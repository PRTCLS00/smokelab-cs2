//! SQLite storage. One connection behind a mutex: the app is single-user and
//! queries are small, so this keeps CPU use and complexity minimal.

pub mod catalog;
pub mod coverage;
pub mod demos;
pub mod learning;
pub mod lineups;
pub mod packs;
pub mod settings;

use crate::error::AppResult;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

const MIGRATIONS: &[(&str, &str)] = &[
    ("001_init", include_str!("../../migrations/001_init.sql")),
    ("002_seed_maps", include_str!("../../migrations/002_seed_maps.sql")),
    ("003_demo_imports", include_str!("../../migrations/003_demo_imports.sql")),
    ("004_outline_trajectories", include_str!("../../migrations/004_outline_trajectories.sql")),
];

pub struct Db {
    conn: Mutex<Connection>,
    media_dir: PathBuf,
}

pub fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

impl Db {
    /// Open (or create) the database at `path`; media files live in `media_dir`.
    pub fn open(path: &Path, media_dir: PathBuf) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::create_dir_all(&media_dir)?;
        let conn = Connection::open(path)?;
        Self::init(conn, media_dir)
    }

    /// In-memory database for tests.
    pub fn open_in_memory(media_dir: PathBuf) -> AppResult<Self> {
        std::fs::create_dir_all(&media_dir)?;
        Self::init(Connection::open_in_memory()?, media_dir)
    }

    fn init(conn: Connection, media_dir: PathBuf) -> AppResult<Self> {
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
        migrate(&conn)?;
        Ok(Db { conn: Mutex::new(conn), media_dir })
    }

    pub fn conn(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn media_dir(&self) -> &Path {
        &self.media_dir
    }

    pub fn media_abs(&self, rel: &str) -> String {
        self.media_dir.join(rel).to_string_lossy().into_owned()
    }
}

fn migrate(conn: &Connection) -> AppResult<()> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    for (i, (_name, sql)) in MIGRATIONS.iter().enumerate() {
        let target = (i + 1) as i64;
        if version < target {
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(sql)?;
            tx.execute_batch(&format!("PRAGMA user_version = {target}"))?;
            tx.commit()?;
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn test_db() -> (Db, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::open_in_memory(dir.path().join("media")).unwrap();
    (db, dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_apply_and_seed_maps() {
        let (db, _d) = test_db();
        let c = db.conn();
        let v: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v as usize, MIGRATIONS.len());
        let n: i64 = c.query_row("SELECT count(*) FROM maps", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 10);
        let active: i64 = c
            .query_row("SELECT count(*) FROM maps WHERE pool_status='active_duty'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(active, 7);
        // No lineups, spawns or observations are shipped: nothing invented.
        for t in ["lineups", "spawns", "destinations", "pro_observations", "media"] {
            let n: i64 = c.query_row(&format!("SELECT count(*) FROM {t}"), [], |r| r.get(0)).unwrap();
            assert_eq!(n, 0, "{t} must start empty");
        }
    }

    #[test]
    fn reopening_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("db.sqlite");
        drop(Db::open(&p, dir.path().join("m")).unwrap());
        let db = Db::open(&p, dir.path().join("m")).unwrap();
        let n: i64 = db.conn().query_row("SELECT count(*) FROM maps", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 10);
    }
}
