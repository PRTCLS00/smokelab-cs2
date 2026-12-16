//! Maps, map versions, spawns, destinations and per-map preferences.
use super::{now, Db};
use crate::error::{AppError, AppResult};
use crate::models::*;
use rusqlite::{params, OptionalExtension, Row};

fn row_spawn(r: &Row) -> rusqlite::Result<Spawn> {
    Ok(Spawn {
        id: r.get(0)?,
        map_id: r.get(1)?,
        side: r.get(2)?,
        spawn_number: r.get(3)?,
        label: r.get(4)?,
        pos_x: r.get(5)?,
        pos_y: r.get(6)?,
        pos_z: r.get(7)?,
        yaw: r.get(8)?,
        origin: r.get(9)?,
    })
}

const SPAWN_COLS: &str = "id, map_id, side, spawn_number, label, pos_x, pos_y, pos_z, yaw, origin";

impl Db {
    pub fn list_maps(&self) -> AppResult<Vec<MapInfo>> {
        let c = self.conn();
        let mut st = c.prepare(
            "SELECT m.id, m.name, m.internal_name, m.pool_status, m.pool_note, m.pool_checked_at, m.sort_order,
                    v.label,
                    (SELECT count(*) FROM lineups l WHERE l.map_id = m.id),
                    (SELECT count(*) FROM lineups l WHERE l.map_id = m.id AND l.status = 'verified'),
                    (SELECT count(*) FROM spawns s WHERE s.map_id = m.id)
             FROM maps m LEFT JOIN map_versions v ON v.id = m.current_version_id
             ORDER BY m.sort_order, m.name",
        )?;
        let rows = st.query_map([], |r| {
            Ok(MapInfo {
                id: r.get(0)?,
                name: r.get(1)?,
                internal_name: r.get(2)?,
                pool_status: r.get(3)?,
                pool_note: r.get(4)?,
                pool_checked_at: r.get(5)?,
                sort_order: r.get(6)?,
                current_version: r.get(7)?,
                lineup_count: r.get(8)?,
                verified_count: r.get(9)?,
                spawn_count: r.get(10)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Resolve a GSI map name ("de_ancient", "workshop/123/de_ancient") to a map id.
    pub fn map_id_for_internal(&self, internal: &str) -> AppResult<Option<String>> {
        let name = internal.rsplit('/').next().unwrap_or(internal);
        Ok(self
            .conn()
            .query_row("SELECT id FROM maps WHERE internal_name = ?1", [name], |r| r.get(0))
            .optional()?)
    }

    pub fn ensure_map(&self, map_id: &str) -> AppResult<()> {
        let n: i64 = self.conn().query_row("SELECT count(*) FROM maps WHERE id=?1", [map_id], |r| r.get(0))?;
        if n == 0 {
            return Err(AppError::NotFound(format!("map {map_id}")));
        }
        Ok(())
    }

    // ------------------------------------------------------------ spawns
    pub fn list_spawns(&self, map_id: &str, side: Option<&str>) -> AppResult<Vec<Spawn>> {
        let c = self.conn();
        let sql = format!(
            "SELECT {SPAWN_COLS} FROM spawns WHERE map_id = ?1 AND (?2 IS NULL OR side = ?2) ORDER BY side DESC, spawn_number"
        );
        let mut st = c.prepare(&sql)?;
        let rows = st.query_map(params![map_id, side], row_spawn)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn get_spawn(&self, id: i64) -> AppResult<Option<Spawn>> {
        let c = self.conn();
        Ok(c.query_row(&format!("SELECT {SPAWN_COLS} FROM spawns WHERE id=?1"), [id], row_spawn).optional()?)
    }

    pub fn upsert_spawn(&self, s: &SpawnInput, origin: &str) -> AppResult<i64> {
        check_enum("side", &s.side, SIDES)?;
        if s.spawn_number < 1 {
            return Err(AppError::invalid("spawn number must be 1 or more"));
        }
        self.ensure_map(&s.map_id)?;
        let c = self.conn();
        if let Some(id) = s.id {
            c.execute(
                "UPDATE spawns SET side=?2, spawn_number=?3, label=?4, pos_x=?5, pos_y=?6, pos_z=?7, yaw=?8 WHERE id=?1",
                params![id, s.side, s.spawn_number, s.label, s.pos_x, s.pos_y, s.pos_z, s.yaw],
            )?;
            Ok(id)
        } else {
            c.execute(
                "INSERT INTO spawns (map_id, side, spawn_number, label, pos_x, pos_y, pos_z, yaw, origin, created_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
                 ON CONFLICT(map_id, side, spawn_number) DO UPDATE SET
                   label=COALESCE(excluded.label,label), pos_x=COALESCE(excluded.pos_x,pos_x),
                   pos_y=COALESCE(excluded.pos_y,pos_y), pos_z=COALESCE(excluded.pos_z,pos_z), yaw=COALESCE(excluded.yaw,yaw)",
                params![s.map_id, s.side, s.spawn_number, s.label, s.pos_x, s.pos_y, s.pos_z, s.yaw, origin, now()],
            )?;
            Ok(c.query_row(
                "SELECT id FROM spawns WHERE map_id=?1 AND side=?2 AND spawn_number=?3",
                params![s.map_id, s.side, s.spawn_number],
                |r| r.get(0),
            )?)
        }
    }

    pub fn delete_spawn(&self, id: i64) -> AppResult<()> {
        self.conn().execute("DELETE FROM spawns WHERE id=?1", [id])?;
        Ok(())
    }

    // ------------------------------------------------------------ destinations
    pub fn list_destinations(&self, map_id: &str) -> AppResult<Vec<Destination>> {
        let c = self.conn();
        let mut st = c.prepare(
            "SELECT d.id, d.map_id, d.name, d.area, d.description,
                    (SELECT count(*) FROM lineups l WHERE l.destination_id = d.id)
             FROM destinations d WHERE d.map_id = ?1 ORDER BY d.area, d.name",
        )?;
        let rows = st.query_map([map_id], |r| {
            Ok(Destination {
                id: r.get(0)?,
                map_id: r.get(1)?,
                name: r.get(2)?,
                area: r.get(3)?,
                description: r.get(4)?,
                lineup_count: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn upsert_destination(&self, d: &DestinationInput) -> AppResult<i64> {
        let name = d.name.trim();
        if name.is_empty() {
            return Err(AppError::invalid("destination name is required"));
        }
        self.ensure_map(&d.map_id)?;
        let c = self.conn();
        if let Some(id) = d.id {
            c.execute(
                "UPDATE destinations SET name=?2, area=?3, description=?4 WHERE id=?1",
                params![id, name, d.area, d.description],
            )?;
            Ok(id)
        } else {
            c.execute(
                "INSERT INTO destinations (map_id, name, area, description, created_at) VALUES (?1,?2,?3,?4,?5)
                 ON CONFLICT(map_id, name) DO UPDATE SET area=COALESCE(excluded.area,area),
                   description=COALESCE(excluded.description,description)",
                params![d.map_id, name, d.area, d.description, now()],
            )?;
            Ok(c.query_row(
                "SELECT id FROM destinations WHERE map_id=?1 AND name=?2",
                params![d.map_id, name],
                |r| r.get(0),
            )?)
        }
    }

    pub fn delete_destination(&self, id: i64) -> AppResult<()> {
        self.conn().execute("DELETE FROM destinations WHERE id=?1", [id])?;
        Ok(())
    }

    // ------------------------------------------------------------ preferences
    pub fn preferred_destination(&self, map_id: &str) -> AppResult<Option<i64>> {
        Ok(self
            .conn()
            .query_row(
                "SELECT preferred_destination_id FROM map_preferences WHERE map_id=?1",
                [map_id],
                |r| r.get::<_, Option<i64>>(0),
            )
            .optional()?
            .flatten())
    }

    pub fn set_preferred_destination(&self, map_id: &str, destination_id: Option<i64>) -> AppResult<()> {
        self.ensure_map(map_id)?;
        self.conn().execute(
            "INSERT INTO map_preferences (map_id, preferred_destination_id) VALUES (?1, ?2)
             ON CONFLICT(map_id) DO UPDATE SET preferred_destination_id = excluded.preferred_destination_id",
            params![map_id, destination_id],
        )?;
        Ok(())
    }

    // ------------------------------------------------------------ map versions
    /// Record a new map version (e.g. after a Valve update) and flag every
    /// verified/recreated lineup tested on an older version for revalidation.
    /// Returns how many lineups were flagged.
    pub fn register_map_version(&self, map_id: &str, label: &str, notes: Option<&str>) -> AppResult<i64> {
        let label = label.trim();
        if label.is_empty() {
            return Err(AppError::invalid("version label is required"));
        }
        self.ensure_map(map_id)?;
        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO map_versions (map_id, label, detected_at, notes) VALUES (?1, ?2, ?3, ?4)",
            params![map_id, label, now(), notes],
        )?;
        let vid = tx.last_insert_rowid();
        tx.execute("UPDATE maps SET current_version_id=?2 WHERE id=?1", params![map_id, vid])?;
        let flagged = tx.execute(
            "UPDATE lineups SET status='needs_revalidation', updated_at=?3
             WHERE map_id=?1 AND status IN ('verified','recreated')
               AND (map_version_id IS NULL OR map_version_id <> ?2)",
            params![map_id, vid, now()],
        )? as i64;
        tx.execute(
            "INSERT INTO update_history (kind, source, version, summary, flagged, at) VALUES ('map_version', ?1, ?2, ?3, ?4, ?5)",
            params![map_id, label, format!("New {map_id} version {label}: {flagged} lineup(s) flagged for revalidation"), flagged, now()],
        )?;
        tx.commit()?;
        Ok(flagged)
    }

    pub fn current_map_version(&self, map_id: &str) -> AppResult<Option<i64>> {
        Ok(self
            .conn()
            .query_row("SELECT current_version_id FROM maps WHERE id=?1", [map_id], |r| r.get::<_, Option<i64>>(0))
            .optional()?
            .flatten())
    }
}

#[cfg(test)]
mod tests {
    use crate::db::test_db;
    use crate::models::*;

    #[test]
    fn resolves_gsi_map_names() {
        let (db, _d) = test_db();
        assert_eq!(db.map_id_for_internal("de_ancient").unwrap().as_deref(), Some("ancient"));
        assert_eq!(db.map_id_for_internal("workshop/123456/de_nuke").unwrap().as_deref(), Some("nuke"));
        assert_eq!(db.map_id_for_internal("de_unknown").unwrap(), None);
    }

    #[test]
    fn spawn_upsert_is_keyed_by_number() {
        let (db, _d) = test_db();
        let input = SpawnInput {
            id: None, map_id: "ancient".into(), side: "T".into(), spawn_number: 1,
            label: None, pos_x: Some(1.0), pos_y: Some(2.0), pos_z: Some(3.0), yaw: None,
        };
        let a = db.upsert_spawn(&input, "user").unwrap();
        let b = db.upsert_spawn(&SpawnInput { label: Some("Back left".into()), ..input.clone() }, "user").unwrap();
        assert_eq!(a, b);
        let spawns = db.list_spawns("ancient", Some("T")).unwrap();
        assert_eq!(spawns.len(), 1);
        assert_eq!(spawns[0].label.as_deref(), Some("Back left"));
        assert!(db.upsert_spawn(&SpawnInput { side: "X".into(), ..input }, "user").is_err());
    }
}
