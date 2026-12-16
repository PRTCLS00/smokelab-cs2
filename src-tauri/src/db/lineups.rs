//! Lineups: listing with filters, detail, editor writes, media, favorites, notes.
use super::{now, Db};
use crate::error::{AppError, AppResult};
use crate::models::*;
use rusqlite::types::Value;
use rusqlite::{params, params_from_iter, OptionalExtension, Row};
use sha2::{Digest, Sha256};
use std::path::Path;

const SUMMARY_SELECT: &str = "
SELECT l.id, l.uuid, l.map_id, l.side, l.grenade, l.title, l.destination_id, d.name, d.area,
       l.spawn_id, s.spawn_number, l.is_instant, l.throw_technique, l.movement, l.difficulty,
       l.status, l.origin,
       (SELECT group_concat(category) FROM lineup_categories c WHERE c.lineup_id = l.id),
       (SELECT count(*) FROM pro_observations o WHERE o.lineup_id = l.id),
       (SELECT max(match_date) FROM pro_observations o WHERE o.lineup_id = l.id),
       (SELECT file_path FROM media m WHERE m.lineup_id = l.id AND m.kind = 'aim' ORDER BY m.id LIMIT 1),
       EXISTS (SELECT 1 FROM favorites f WHERE f.lineup_id = l.id),
       COALESCE(p.level, 'unlearned')
FROM lineups l
LEFT JOIN destinations d ON d.id = l.destination_id
LEFT JOIN spawns s ON s.id = l.spawn_id
LEFT JOIN progress p ON p.lineup_id = l.id";

impl Db {
    fn row_summary(&self, r: &Row) -> rusqlite::Result<LineupSummary> {
        let cats: Option<String> = r.get(17)?;
        let aim: Option<String> = r.get(20)?;
        Ok(LineupSummary {
            id: r.get(0)?,
            uuid: r.get(1)?,
            map_id: r.get(2)?,
            side: r.get(3)?,
            grenade: r.get(4)?,
            title: r.get(5)?,
            destination_id: r.get(6)?,
            destination_name: r.get(7)?,
            area: r.get(8)?,
            spawn_id: r.get(9)?,
            spawn_number: r.get(10)?,
            is_instant: r.get::<_, i64>(11)? != 0,
            throw_technique: r.get(12)?,
            movement: r.get(13)?,
            difficulty: r.get(14)?,
            status: r.get(15)?,
            origin: r.get(16)?,
            categories: cats
                .map(|c| c.split(',').map(str::to_string).collect())
                .unwrap_or_default(),
            pro_observation_count: r.get(18)?,
            last_pro_observation: r.get(19)?,
            aim_image: aim.map(|p| self.media_abs(&p)),
            favorite: r.get::<_, i64>(21)? != 0,
            level: r.get(22)?,
        })
    }

    pub fn list_lineups(&self, f: &LineupFilter) -> AppResult<Vec<LineupSummary>> {
        let mut wh: Vec<String> = vec![];
        let mut ps: Vec<Value> = vec![];
        let push = |clause: &str, v: Option<Value>, wh: &mut Vec<String>, ps: &mut Vec<Value>| {
            if let Some(v) = v {
                ps.push(v);
                wh.push(clause.replace('?', &format!("?{}", ps.len())));
            } else {
                wh.push(clause.to_string());
            }
        };
        if let Some(m) = &f.map_id {
            push("l.map_id = ?", Some(m.clone().into()), &mut wh, &mut ps);
        }
        if let Some(s) = &f.side {
            push("l.side = ?", Some(s.clone().into()), &mut wh, &mut ps);
        }
        if let Some(g) = &f.grenade {
            push("l.grenade = ?", Some(g.clone().into()), &mut wh, &mut ps);
        }
        if let Some(c) = &f.category {
            push(
                "EXISTS (SELECT 1 FROM lineup_categories c WHERE c.lineup_id = l.id AND c.category = ?)",
                Some(c.clone().into()),
                &mut wh,
                &mut ps,
            );
        }
        if let Some(d) = f.destination_id {
            push("l.destination_id = ?", Some(d.into()), &mut wh, &mut ps);
        }
        if let Some(a) = &f.area {
            push("d.area = ?", Some(a.clone().into()), &mut wh, &mut ps);
        }
        if let Some(md) = f.max_difficulty {
            push("(l.difficulty IS NULL OR l.difficulty <= ?)", Some(md.into()), &mut wh, &mut ps);
        }
        if let Some(sts) = &f.statuses {
            if !sts.is_empty() {
                let mut ph = vec![];
                for s in sts {
                    ps.push(s.clone().into());
                    ph.push(format!("?{}", ps.len()));
                }
                wh.push(format!("l.status IN ({})", ph.join(",")));
            }
        }
        if f.pro_only == Some(true) {
            push("EXISTS (SELECT 1 FROM pro_observations o WHERE o.lineup_id = l.id)", None, &mut wh, &mut ps);
        }
        if let Some(days) = f.pro_within_days.filter(|d| *d > 0) {
            push(
                "EXISTS (SELECT 1 FROM pro_observations o WHERE o.lineup_id = l.id AND o.match_date >= date('now', '-' || ? || ' days'))",
                Some(days.into()),
                &mut wh,
                &mut ps,
            );
        }
        if f.favorites_only == Some(true) {
            push("EXISTS (SELECT 1 FROM favorites fv WHERE fv.lineup_id = l.id)", None, &mut wh, &mut ps);
        }
        if f.hide_mastered == Some(true) || f.unmastered_only == Some(true) {
            push("COALESCE(p.level,'unlearned') <> 'mastered'", None, &mut wh, &mut ps);
        }
        if f.instant_only == Some(true) {
            push("l.is_instant = 1", None, &mut wh, &mut ps);
        }
        if f.user_only == Some(true) {
            push("l.origin = 'user'", None, &mut wh, &mut ps);
        }
        // Every word must appear somewhere ("mid door smoke" finds "Smoke to Mid Doors").
        for q in f.search.iter().flat_map(|s| s.split_whitespace()) {
            ps.push(format!("%{q}%").into());
            let n = ps.len();
            wh.push(format!("(l.title LIKE ?{n} OR d.name LIKE ?{n} OR l.tactical_purpose LIKE ?{n})"));
        }
        let mut sql = SUMMARY_SELECT.to_string();
        if !wh.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&wh.join(" AND "));
        }
        sql.push_str(
            " ORDER BY CASE l.status WHEN 'verified' THEN 0 WHEN 'recreated' THEN 1 WHEN 'observed' THEN 2 ELSE 3 END,
               d.area, d.name, s.spawn_number, l.title",
        );
        let c = self.conn();
        let mut st = c.prepare(&sql)?;
        let rows = st.query_map(params_from_iter(ps.iter()), |r| self.row_summary(r))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn get_summary(&self, id: i64) -> AppResult<LineupSummary> {
        let c = self.conn();
        c.query_row(&format!("{SUMMARY_SELECT} WHERE l.id = ?1"), [id], |r| self.row_summary(r))
            .optional()?
            .ok_or_else(|| AppError::NotFound(format!("lineup {id}")))
    }

    pub fn get_lineup(&self, id: i64) -> AppResult<LineupDetail> {
        let summary = self.get_summary(id)?;
        let spawn = match summary.spawn_id {
            Some(sid) => self.get_spawn(sid)?,
            None => None,
        };
        let progress = self.get_progress(id)?;
        let c = self.conn();
        #[allow(clippy::type_complexity)]
        let (timing, dep, purpose, mistakes, quality, vgroup, vnotes, setpos, setang, version, vat, vby, cat, uat): (
            Option<String>, Option<i64>, Option<String>, Option<String>, Option<String>, Option<String>,
            Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>,
            String, String,
        ) = c.query_row(
            "SELECT l.timing, l.deployment_time_ms, l.tactical_purpose, l.common_mistakes, l.quality_notes,
                    l.variant_group, l.variant_notes, l.setpos, l.setang, v.label, l.verified_at, l.verified_by,
                    l.created_at, l.updated_at
             FROM lineups l LEFT JOIN map_versions v ON v.id = l.map_version_id WHERE l.id = ?1",
            [id],
            |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?,
                    r.get(7)?, r.get(8)?, r.get(9)?, r.get(10)?, r.get(11)?, r.get(12)?, r.get(13)?))
            },
        )?;

        let mut st_media = c.prepare(
            "SELECT id, kind, file_path, width, height, origin, attribution, license, crop
             FROM media WHERE lineup_id = ?1 ORDER BY id",
        )?;
        let media = st_media
            .query_map([id], |r| {
                let rel: String = r.get(2)?;
                Ok(Media {
                    id: r.get(0)?,
                    kind: r.get(1)?,
                    path: self.media_abs(&rel),
                    width: r.get(3)?,
                    height: r.get(4)?,
                    origin: r.get(5)?,
                    attribution: r.get(6)?,
                    license: r.get(7)?,
                    crop: r.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut st_src = c.prepare(
            "SELECT id, kind, url, title, author, license, accessed_at FROM sources WHERE lineup_id = ?1 ORDER BY id",
        )?;
        let sources = st_src
            .query_map([id], |r| {
                Ok(SourceRef {
                    id: r.get(0)?,
                    kind: r.get(1)?,
                    url: r.get(2)?,
                    title: r.get(3)?,
                    author: r.get(4)?,
                    license: r.get(5)?,
                    accessed_at: r.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let observations = list_observations_where(&c, "o.lineup_id = ?1", params![id])?;
        let note: Option<String> = c
            .query_row("SELECT body FROM personal_notes WHERE lineup_id=?1", [id], |r| r.get(0))
            .optional()?;
        drop(st_media);
        drop(st_src);
        drop(c);

        let variations = match &vgroup {
            Some(g) => {
                let c = self.conn();
                let mut st = c.prepare(&format!(
                    "{SUMMARY_SELECT} WHERE l.variant_group = ?1 AND l.map_id = ?2 AND l.id <> ?3 ORDER BY l.title"
                ))?;
                let v = st
                    .query_map(params![g, summary.map_id, id], |r| self.row_summary(r))?
                    .collect::<Result<Vec<_>, _>>()?;
                v
            }
            None => vec![],
        };

        Ok(LineupDetail {
            summary,
            spawn,
            timing,
            deployment_time_ms: dep,
            tactical_purpose: purpose,
            common_mistakes: mistakes,
            quality_notes: quality,
            variant_group: vgroup,
            variant_notes: vnotes,
            setpos,
            setang,
            map_version: version,
            verified_at: vat,
            verified_by: vby,
            created_at: cat,
            updated_at: uat,
            media,
            sources,
            observations,
            variations,
            progress,
            note,
        })
    }

    fn validate_lineup(&self, l: &LineupInput) -> AppResult<()> {
        check_enum("side", &l.side, SIDES)?;
        check_enum("grenade", &l.grenade, GRENADES)?;
        if let Some(t) = &l.throw_technique {
            check_enum("throw technique", t, TECHNIQUES)?;
        }
        for c in &l.categories {
            check_enum("category", c, CATEGORIES)?;
        }
        if l.title.trim().is_empty() {
            return Err(AppError::invalid("title is required"));
        }
        if let Some(d) = l.difficulty {
            if !(1..=5).contains(&d) {
                return Err(AppError::invalid("difficulty must be 1-5"));
            }
        }
        if l.is_instant && l.spawn_id.is_none() {
            return Err(AppError::invalid("an instant lineup needs a spawn"));
        }
        self.ensure_map(&l.map_id)?;
        Ok(())
    }

    /// Insert or update a lineup. New lineups start as 'recreated' when they
    /// come from the user (tested by them but not yet marked verified).
    pub fn upsert_lineup(&self, l: &LineupInput, origin: &str, status: &str) -> AppResult<i64> {
        self.validate_lineup(l)?;
        check_enum("status", status, STATUSES)?;
        let (throw, ang) = (parse_setpos(l.setpos.as_deref()), parse_setang(l.setang.as_deref()));
        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        let ts = now();
        let id = if let Some(id) = l.id {
            let n = tx.execute(
                "UPDATE lineups SET map_id=?2, side=?3, grenade=?4, title=?5, destination_id=?6, spawn_id=?7,
                   is_instant=?8, throw_technique=?9, movement=?10, timing=?11, deployment_time_ms=?12,
                   difficulty=?13, tactical_purpose=?14, common_mistakes=?15, quality_notes=?16,
                   variant_group=?17, variant_notes=?18, setpos=?19, setang=?20,
                   throw_x=?21, throw_y=?22, throw_z=?23, pitch=?24, yaw=?25, updated_at=?26
                 WHERE id=?1",
                params![id, l.map_id, l.side, l.grenade, l.title.trim(), l.destination_id, l.spawn_id,
                    l.is_instant as i64, l.throw_technique, l.movement, l.timing, l.deployment_time_ms,
                    l.difficulty, l.tactical_purpose, l.common_mistakes, l.quality_notes, l.variant_group,
                    l.variant_notes, l.setpos, l.setang, throw.map(|t| t.0), throw.map(|t| t.1),
                    throw.map(|t| t.2), ang.map(|a| a.0), ang.map(|a| a.1), ts],
            )?;
            if n == 0 {
                return Err(AppError::NotFound(format!("lineup {id}")));
            }
            id
        } else {
            let uuid = l.uuid.clone().unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            tx.execute(
                "INSERT INTO lineups (uuid, map_id, side, grenade, title, destination_id, spawn_id, is_instant,
                   throw_technique, movement, timing, deployment_time_ms, difficulty, tactical_purpose,
                   common_mistakes, quality_notes, variant_group, variant_notes, setpos, setang,
                   throw_x, throw_y, throw_z, pitch, yaw, status, origin, created_at, updated_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25,?26,?27,?28,?28)",
                params![uuid, l.map_id, l.side, l.grenade, l.title.trim(), l.destination_id, l.spawn_id,
                    l.is_instant as i64, l.throw_technique, l.movement, l.timing, l.deployment_time_ms,
                    l.difficulty, l.tactical_purpose, l.common_mistakes, l.quality_notes, l.variant_group,
                    l.variant_notes, l.setpos, l.setang, throw.map(|t| t.0), throw.map(|t| t.1),
                    throw.map(|t| t.2), ang.map(|a| a.0), ang.map(|a| a.1), status, origin, ts],
            )?;
            tx.last_insert_rowid()
        };
        tx.execute("DELETE FROM lineup_categories WHERE lineup_id=?1", [id])?;
        let mut cats = l.categories.clone();
        if l.is_instant && !cats.iter().any(|c| c == "instant") {
            cats.push("instant".into());
        }
        cats.sort();
        cats.dedup();
        for cat in &cats {
            tx.execute("INSERT INTO lineup_categories (lineup_id, category) VALUES (?1, ?2)", params![id, cat])?;
        }
        tx.execute("DELETE FROM sources WHERE lineup_id=?1", [id])?;
        for s in &l.sources {
            tx.execute(
                "INSERT INTO sources (lineup_id, kind, url, title, author, license, accessed_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![id, s.kind, s.url, s.title, s.author, s.license, s.accessed_at],
            )?;
        }
        tx.commit()?;
        Ok(id)
    }

    pub fn delete_lineup(&self, id: i64) -> AppResult<()> {
        let rels: Vec<String> = {
            let c = self.conn();
            let mut st = c.prepare("SELECT file_path FROM media WHERE lineup_id=?1")?;
            let v = st.query_map([id], |r| r.get(0))?.collect::<Result<_, _>>()?;
            c.execute("DELETE FROM lineups WHERE id=?1", [id])?;
            v
        };
        for rel in rels {
            let _ = std::fs::remove_file(self.media_dir().join(rel));
        }
        Ok(())
    }

    /// Change trust status. Marking 'verified' stamps the date and the current map version.
    pub fn set_lineup_status(&self, id: i64, status: &str) -> AppResult<()> {
        check_enum("status", status, STATUSES)?;
        let map_id: String = self
            .conn()
            .query_row("SELECT map_id FROM lineups WHERE id=?1", [id], |r| r.get(0))
            .optional()?
            .ok_or_else(|| AppError::NotFound(format!("lineup {id}")))?;
        let version = self.current_map_version(&map_id)?;
        let c = self.conn();
        if status == "verified" {
            c.execute(
                "UPDATE lineups SET status='verified', verified_at=?2, verified_by='user', map_version_id=?3, updated_at=?2 WHERE id=?1",
                params![id, now(), version],
            )?;
        } else {
            c.execute("UPDATE lineups SET status=?2, updated_at=?3 WHERE id=?1", params![id, status, now()])?;
        }
        Ok(())
    }

    pub fn set_favorite(&self, id: i64, fav: bool) -> AppResult<()> {
        let c = self.conn();
        if fav {
            c.execute("INSERT OR IGNORE INTO favorites (lineup_id, added_at) VALUES (?1, ?2)", params![id, now()])?;
        } else {
            c.execute("DELETE FROM favorites WHERE lineup_id=?1", [id])?;
        }
        Ok(())
    }

    pub fn set_note(&self, id: i64, body: &str) -> AppResult<()> {
        let c = self.conn();
        if body.trim().is_empty() {
            c.execute("DELETE FROM personal_notes WHERE lineup_id=?1", [id])?;
        } else {
            c.execute(
                "INSERT INTO personal_notes (lineup_id, body, updated_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(lineup_id) DO UPDATE SET body=excluded.body, updated_at=excluded.updated_at",
                params![id, body, now()],
            )?;
        }
        Ok(())
    }

    /// Copy a real screenshot/video into the media dir (content-addressed) and attach it.
    pub fn add_media(&self, lineup_id: i64, kind: &str, src: &Path, origin: &str, attribution: Option<&str>, license: Option<&str>) -> AppResult<i64> {
        check_enum("media kind", kind, MEDIA_KINDS)?;
        let bytes = std::fs::read(src)?;
        let ext = src
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .filter(|e| ["png", "jpg", "jpeg", "webp", "mp4", "webm"].contains(&e.as_str()))
            .ok_or_else(|| AppError::invalid("supported files: png, jpg, webp, mp4, webm"))?;
        let hash = hex(&Sha256::digest(&bytes));
        let rel = format!("{}/{}.{}", &hash[..2], hash, ext);
        let dest = self.media_dir().join(&rel);
        if !dest.exists() {
            std::fs::create_dir_all(dest.parent().unwrap())?;
            std::fs::write(&dest, &bytes)?;
        }
        let (w, h) = image_size(&bytes).map(|(w, h)| (Some(w), Some(h))).unwrap_or((None, None));
        let c = self.conn();
        c.execute(
            "INSERT INTO media (lineup_id, kind, file_path, sha256, width, height, origin, attribution, license, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![lineup_id, kind, rel, hash, w, h, origin, attribution, license, now()],
        )?;
        c.execute("UPDATE lineups SET updated_at=?2 WHERE id=?1", params![lineup_id, now()])?;
        Ok(c.last_insert_rowid())
    }

    pub fn remove_media(&self, media_id: i64) -> AppResult<()> {
        let c = self.conn();
        let rel: Option<String> =
            c.query_row("SELECT file_path FROM media WHERE id=?1", [media_id], |r| r.get(0)).optional()?;
        c.execute("DELETE FROM media WHERE id=?1", [media_id])?;
        if let Some(rel) = rel {
            let still: i64 = c.query_row("SELECT count(*) FROM media WHERE file_path=?1", [&rel], |r| r.get(0))?;
            if still == 0 {
                let _ = std::fs::remove_file(self.media_dir().join(rel));
            }
        }
        Ok(())
    }

    pub fn set_media_crop(&self, media_id: i64, crop: Option<&str>) -> AppResult<()> {
        if let Some(c) = crop {
            serde_json::from_str::<serde_json::Value>(c)?;
        }
        self.conn().execute("UPDATE media SET crop=?2 WHERE id=?1", params![media_id, crop])?;
        Ok(())
    }

    pub fn instant_grid(&self, map_id: &str, side: &str) -> AppResult<InstantGrid> {
        check_enum("side", side, SIDES)?;
        let spawns = self.list_spawns(map_id, Some(side))?;
        let lineups = self.list_lineups(&LineupFilter {
            map_id: Some(map_id.into()),
            side: Some(side.into()),
            instant_only: Some(true),
            ..Default::default()
        })?;
        let mut destinations = self.list_destinations(map_id)?;
        destinations.retain(|d| lineups.iter().any(|l| l.destination_id == Some(d.id)));
        Ok(InstantGrid {
            map_id: map_id.into(),
            side: side.into(),
            spawns,
            destinations,
            lineups,
            preferred_destination_id: self.preferred_destination(map_id)?,
        })
    }

    pub fn list_observations(&self, map_id: Option<&str>, unmatched_only: bool) -> AppResult<Vec<ProObservation>> {
        let c = self.conn();
        let clause = match (map_id.is_some(), unmatched_only) {
            (true, true) => "o.map_id = ?1 AND o.lineup_id IS NULL",
            (true, false) => "o.map_id = ?1",
            (false, true) => "o.lineup_id IS NULL AND ?1 IS NULL",
            (false, false) => "?1 IS NULL",
        };
        list_observations_where(&c, clause, params![map_id])
    }
}

pub(crate) fn list_observations_where(
    c: &rusqlite::Connection,
    clause: &str,
    p: &[&dyn rusqlite::ToSql],
) -> AppResult<Vec<ProObservation>> {
    let sql = format!(
        "SELECT o.id, o.map_id, o.grenade, o.side, o.player, o.steam_id, o.team, o.opponent, o.tournament,
                o.match_date, o.round_number, o.tick, o.throw_x, o.throw_y, o.throw_z, o.pitch, o.yaw,
                o.land_x, o.land_y, o.land_z, o.demo_file, o.demo_sha256, o.source_url, l.uuid,
                o.technique, o.throw_strength, o.airborne, o.crouched, o.speed, o.secs_after_freeze, o.flight_ms,
                o.throw_place, o.land_place, o.spawn_distance, o.game_build, o.trajectory, o.land_elevation
         FROM pro_observations o LEFT JOIN lineups l ON l.id = o.lineup_id
         WHERE {clause} ORDER BY o.match_date DESC, o.round_number LIMIT 2000"
    );
    let mut st = c.prepare(&sql)?;
    let rows = st.query_map(p, |r| {
        Ok(ProObservation {
            id: r.get(0)?,
            map_id: r.get(1)?,
            grenade: r.get(2)?,
            side: r.get(3)?,
            player: r.get(4)?,
            steam_id: r.get(5)?,
            team: r.get(6)?,
            opponent: r.get(7)?,
            tournament: r.get(8)?,
            match_date: r.get(9)?,
            round_number: r.get(10)?,
            tick: r.get(11)?,
            throw_x: r.get(12)?,
            throw_y: r.get(13)?,
            throw_z: r.get(14)?,
            pitch: r.get(15)?,
            yaw: r.get(16)?,
            land_x: r.get(17)?,
            land_y: r.get(18)?,
            land_z: r.get(19)?,
            demo_file: r.get(20)?,
            demo_sha256: r.get(21)?,
            source_url: r.get(22)?,
            lineup_uuid: r.get(23)?,
            technique: r.get(24)?,
            throw_strength: r.get(25)?,
            airborne: r.get::<_, Option<i64>>(26)?.map(|v| v != 0),
            crouched: r.get::<_, Option<i64>>(27)?.map(|v| v != 0),
            speed: r.get(28)?,
            secs_after_freeze: r.get(29)?,
            flight_ms: r.get(30)?,
            throw_place: r.get(31)?,
            land_place: r.get(32)?,
            spawn_distance: r.get(33)?,
            game_build: r.get(34)?,
            trajectory: r.get::<_, Option<String>>(35)?.and_then(|j| serde_json::from_str(&j).ok()),
            land_elevation: r.get(36)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// "setpos 123.4 -56 78" -> (x, y, z)
pub fn parse_setpos(s: Option<&str>) -> Option<(f64, f64, f64)> {
    let nums = parse_cmd(s?, "setpos")?;
    (nums.len() >= 3).then(|| (nums[0], nums[1], nums[2]))
}

/// "setang -12.5 90 0" -> (pitch, yaw)
pub fn parse_setang(s: Option<&str>) -> Option<(f64, f64)> {
    let nums = parse_cmd(s?, "setang")?;
    (nums.len() >= 2).then(|| (nums[0], nums[1]))
}

fn parse_cmd(s: &str, cmd: &str) -> Option<Vec<f64>> {
    // Accept "setpos x y z;setang p y r" pasted together.
    let part = s.split(';').map(str::trim).find(|p| p.starts_with(cmd))?;
    let nums: Vec<f64> = part[cmd.len()..].split_whitespace().filter_map(|n| n.parse().ok()).collect();
    Some(nums)
}

/// Read width/height from PNG or JPEG headers (no image decoding).
pub fn image_size(b: &[u8]) -> Option<(i64, i64)> {
    if b.len() > 24 && &b[..8] == b"\x89PNG\r\n\x1a\n" {
        let w = u32::from_be_bytes([b[16], b[17], b[18], b[19]]) as i64;
        let h = u32::from_be_bytes([b[20], b[21], b[22], b[23]]) as i64;
        return Some((w, h));
    }
    if b.len() > 4 && b[0] == 0xFF && b[1] == 0xD8 {
        let mut i = 2;
        while i + 9 < b.len() {
            if b[i] != 0xFF {
                i += 1;
                continue;
            }
            let marker = b[i + 1];
            let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
            if (0xC0..=0xCF).contains(&marker) && marker != 0xC4 && marker != 0xC8 && marker != 0xCC {
                let h = u16::from_be_bytes([b[i + 5], b[i + 6]]) as i64;
                let w = u16::from_be_bytes([b[i + 7], b[i + 8]]) as i64;
                return Some((w, h));
            }
            i += 2 + len;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_db;

    pub(crate) fn sample_input(db: &Db) -> LineupInput {
        // Test fixture only: exercises the code path, never shipped as data.
        let spawn = db
            .upsert_spawn(
                &SpawnInput { id: None, map_id: "ancient".into(), side: "T".into(), spawn_number: 3,
                    label: None, pos_x: None, pos_y: None, pos_z: None, yaw: None },
                "user",
            )
            .unwrap();
        let dest = db
            .upsert_destination(&DestinationInput { id: None, map_id: "ancient".into(), name: "TEST destination".into(),
                area: Some("Mid".into()), description: None })
            .unwrap();
        LineupInput {
            map_id: "ancient".into(),
            side: "T".into(),
            grenade: "smoke".into(),
            title: "TEST lineup".into(),
            destination_id: Some(dest),
            spawn_id: Some(spawn),
            is_instant: true,
            throw_technique: Some("jump_throw".into()),
            setpos: Some("setpos 100.5 -200 30;setang -10 90 0".into()),
            setang: Some("setang -10 90 0".into()),
            categories: vec!["standard".into()],
            ..Default::default()
        }
    }

    #[test]
    fn create_filter_and_detail() {
        let (db, _d) = test_db();
        let input = sample_input(&db);
        let id = db.upsert_lineup(&input, "user", "recreated").unwrap();
        let all = db.list_lineups(&LineupFilter::default()).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].categories, vec!["instant", "standard"]);
        assert_eq!(all[0].spawn_number, Some(3));
        assert!(db.list_lineups(&LineupFilter { map_id: Some("nuke".into()), ..Default::default() }).unwrap().is_empty());
        assert_eq!(db.list_lineups(&LineupFilter { search: Some("test".into()), ..Default::default() }).unwrap().len(), 1);
        assert!(db.list_lineups(&LineupFilter { pro_only: Some(true), ..Default::default() }).unwrap().is_empty());
        assert_eq!(
            db.list_lineups(&LineupFilter { statuses: Some(vec!["recreated".into(), "verified".into()]), ..Default::default() })
                .unwrap()
                .len(),
            1
        );
        let detail = db.get_lineup(id).unwrap();
        assert_eq!(detail.summary.status, "recreated");
        assert_eq!(detail.progress.level, "unlearned");
        let throw: (f64, f64) = db
            .conn()
            .query_row("SELECT throw_x, pitch FROM lineups WHERE id=?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap();
        assert_eq!(throw, (100.5, -10.0));
    }

    #[test]
    fn instant_requires_spawn_and_status_is_validated() {
        let (db, _d) = test_db();
        let mut input = sample_input(&db);
        input.spawn_id = None;
        assert!(db.upsert_lineup(&input, "user", "recreated").is_err());
        let input = sample_input(&db);
        assert!(db.upsert_lineup(&input, "user", "great").is_err());
    }

    #[test]
    fn verify_then_new_map_version_flags_revalidation() {
        let (db, _d) = test_db();
        let id = db.upsert_lineup(&sample_input(&db), "user", "recreated").unwrap();
        db.register_map_version("ancient", "2026-12-01", None).unwrap();
        db.set_lineup_status(id, "verified").unwrap();
        assert_eq!(db.get_summary(id).unwrap().status, "verified");
        let flagged = db.register_map_version("ancient", "2026-12-20", Some("Valve update")).unwrap();
        assert_eq!(flagged, 1);
        assert_eq!(db.get_summary(id).unwrap().status, "needs_revalidation");
        // Other maps are untouched.
        assert_eq!(db.register_map_version("nuke", "2026-12-20", None).unwrap(), 0);
    }

    #[test]
    fn media_is_copied_and_measured() {
        let (db, dir) = test_db();
        let id = db.upsert_lineup(&sample_input(&db), "user", "recreated").unwrap();
        // Minimal 1x1 PNG header for size detection.
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend_from_slice(&1920u32.to_be_bytes());
        png.extend_from_slice(&1440u32.to_be_bytes());
        png.extend_from_slice(&[8, 6, 0, 0, 0]);
        let src = dir.path().join("aim.png");
        std::fs::write(&src, &png).unwrap();
        let mid = db.add_media(id, "aim", &src, "user_import", None, None).unwrap();
        let d = db.get_lineup(id).unwrap();
        assert_eq!(d.media.len(), 1);
        assert_eq!((d.media[0].width, d.media[0].height), (Some(1920), Some(1440)));
        assert!(std::path::Path::new(&d.media[0].path).exists());
        assert!(d.summary.aim_image.is_some());
        db.remove_media(mid).unwrap();
        assert!(!std::path::Path::new(&d.media[0].path).exists());
        assert!(db.add_media(id, "aim", &dir.path().join("x.exe"), "user_import", None, None).is_err());
    }

    #[test]
    fn setpos_parsing() {
        assert_eq!(parse_setpos(Some("setpos 1 2 3")), Some((1.0, 2.0, 3.0)));
        assert_eq!(parse_setpos(Some("setpos 1 2")), None);
        assert_eq!(parse_setang(Some("setpos 1 2 3; setang -5.5 179 0")), Some((-5.5, 179.0)));
        assert_eq!(parse_setang(None), None);
    }
}
