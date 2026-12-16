//! Lineup packs: the portable JSON format used for database updates,
//! community sharing and personal import/export.
//!
//! A pack is a folder containing `smokelab-pack.json` plus the media files it
//! references (paths relative to the JSON file).
use super::{now, Db};
use crate::error::{AppError, AppResult};
use crate::models::*;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path};

pub const PACK_FORMAT: &str = "smokelab-pack";
pub const PACK_VERSION: u32 = 1;
pub const PACK_FILE: &str = "smokelab-pack.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pack {
    pub format: String,
    pub version: u32,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub destinations: Vec<PackDestination>,
    #[serde(default)]
    pub spawns: Vec<PackSpawn>,
    #[serde(default)]
    pub lineups: Vec<PackLineup>,
    #[serde(default)]
    pub observations: Vec<ProObservation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackDestination {
    pub map_id: String,
    pub name: String,
    pub area: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackSpawn {
    pub map_id: String,
    pub side: String,
    pub spawn_number: i64,
    pub label: Option<String>,
    pub pos_x: Option<f64>,
    pub pos_y: Option<f64>,
    pub pos_z: Option<f64>,
    pub yaw: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackMedia {
    pub kind: String,
    pub file: String,
    pub attribution: Option<String>,
    pub license: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackLineup {
    pub uuid: String,
    pub map_id: String,
    pub side: String,
    pub grenade: String,
    pub title: String,
    pub destination: Option<String>,
    pub spawn_number: Option<i64>,
    #[serde(default)]
    pub is_instant: bool,
    pub throw_technique: Option<String>,
    pub movement: Option<String>,
    pub timing: Option<String>,
    pub deployment_time_ms: Option<i64>,
    pub difficulty: Option<i64>,
    pub tactical_purpose: Option<String>,
    pub common_mistakes: Option<String>,
    pub quality_notes: Option<String>,
    pub variant_group: Option<String>,
    pub variant_notes: Option<String>,
    pub setpos: Option<String>,
    pub setang: Option<String>,
    pub status: String,
    pub verified_at: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub sources: Vec<SourceRef>,
    #[serde(default)]
    pub media: Vec<PackMedia>,
    pub updated_at: Option<String>,
}

/// Two throws are the same lineup if they start within 4 units and aim within 0.5 degrees.
pub fn is_geometric_duplicate(a: (f64, f64, f64, f64, f64), b: (f64, f64, f64, f64, f64)) -> bool {
    let d = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) + (a.2 - b.2).powi(2)).sqrt();
    let dyaw = {
        let x = (a.4 - b.4).rem_euclid(360.0);
        x.min(360.0 - x)
    };
    d <= 4.0 && (a.3 - b.3).abs() <= 0.5 && dyaw <= 0.5
}

fn safe_relative(p: &str) -> AppResult<&Path> {
    let path = Path::new(p);
    if path.is_absolute() || path.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(AppError::invalid(format!("unsafe media path in pack: {p}")));
    }
    Ok(path)
}

impl Db {
    pub fn import_pack(&self, pack_json: &Path) -> AppResult<ImportResult> {
        let text = std::fs::read_to_string(pack_json)?;
        let pack: Pack = serde_json::from_str(&text)?;
        if pack.format != PACK_FORMAT {
            return Err(AppError::invalid("not a SmokeLab pack"));
        }
        if pack.version > PACK_VERSION {
            return Err(AppError::invalid(format!("pack version {} is newer than this app supports", pack.version)));
        }
        let base = pack_json.parent().unwrap_or(Path::new("."));
        let mut res = ImportResult::default();

        for d in &pack.destinations {
            self.upsert_destination(&DestinationInput {
                id: None, map_id: d.map_id.clone(), name: d.name.clone(), area: d.area.clone(), description: d.description.clone(),
            })?;
        }
        for s in &pack.spawns {
            self.upsert_spawn(
                &SpawnInput { id: None, map_id: s.map_id.clone(), side: s.side.clone(), spawn_number: s.spawn_number,
                    label: s.label.clone(), pos_x: s.pos_x, pos_y: s.pos_y, pos_z: s.pos_z, yaw: s.yaw },
                "pack",
            )?;
        }

        for pl in &pack.lineups {
            match self.import_lineup(pl, base, &mut res) {
                Ok(()) => {}
                Err(e) => res.warnings.push(format!("{} ({}): {e}", pl.title, pl.uuid)),
            }
        }

        for o in &pack.observations {
            let lineup_id: Option<i64> = match &o.lineup_uuid {
                Some(u) => self.conn().query_row("SELECT id FROM lineups WHERE uuid=?1", [u], |r| r.get(0)).optional()?,
                None => None,
            };
            if self.ensure_map(&o.map_id).is_err() || o.player.trim().is_empty() {
                res.warnings.push(format!("skipped observation with unknown map or player: {}", o.map_id));
                continue;
            }
            let n = self.conn().execute(
                "INSERT OR IGNORE INTO pro_observations (lineup_id, map_id, grenade, side, player, steam_id, team, opponent,
                   tournament, match_date, round_number, tick, throw_x, throw_y, throw_z, pitch, yaw, land_x, land_y, land_z,
                   demo_file, demo_sha256, source_url, imported_at, technique, throw_strength, airborne, crouched, speed,
                   secs_after_freeze, flight_ms, throw_place, land_place, spawn_distance, game_build, trajectory, land_elevation)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,
                   ?25,?26,?27,?28,?29,?30,?31,?32,?33,?34,?35,?36,?37)",
                params![lineup_id, o.map_id, o.grenade, o.side, o.player, o.steam_id, o.team, o.opponent, o.tournament,
                    o.match_date, o.round_number, o.tick, o.throw_x, o.throw_y, o.throw_z, o.pitch, o.yaw, o.land_x,
                    o.land_y, o.land_z, o.demo_file, o.demo_sha256, o.source_url, now(), o.technique, o.throw_strength,
                    o.airborne.map(|b| b as i64), o.crouched.map(|b| b as i64), o.speed, o.secs_after_freeze,
                    o.flight_ms, o.throw_place, o.land_place, o.spawn_distance, o.game_build,
                    o.trajectory.as_ref().map(|t| serde_json::to_string(t).unwrap_or_default()), o.land_elevation],
            )?;
            res.observations_added += n as i64;
        }

        self.add_update_history(
            "pack_import",
            Some(&pack.name),
            Some(&format!("v{}", pack.version)),
            &format!(
                "Imported pack \"{}\": {} added, {} updated, {} duplicates skipped, {} pro observations",
                pack.name, res.added, res.updated, res.duplicates, res.observations_added
            ),
            res.added,
            res.updated,
            res.duplicates,
            0,
        )?;
        Ok(res)
    }

    fn import_lineup(&self, pl: &PackLineup, base: &Path, res: &mut ImportResult) -> AppResult<()> {
        if !["observed", "recreated", "verified"].contains(&pl.status.as_str()) {
            return Err(AppError::invalid(format!("pack status must be observed/recreated/verified, got {}", pl.status)));
        }
        let destination_id = match &pl.destination {
            Some(name) => Some(self.upsert_destination(&DestinationInput {
                id: None, map_id: pl.map_id.clone(), name: name.clone(), area: None, description: None,
            })?),
            None => None,
        };
        let spawn_id: Option<i64> = match pl.spawn_number {
            Some(n) => self
                .conn()
                .query_row(
                    "SELECT id FROM spawns WHERE map_id=?1 AND side=?2 AND spawn_number=?3",
                    params![pl.map_id, pl.side, n],
                    |r| r.get(0),
                )
                .optional()?,
            None => None,
        };
        let existing: Option<(i64, String)> = self
            .conn()
            .query_row("SELECT id, updated_at FROM lineups WHERE uuid=?1", [&pl.uuid], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?;
        let input = LineupInput {
            id: existing.as_ref().map(|e| e.0),
            uuid: Some(pl.uuid.clone()),
            map_id: pl.map_id.clone(),
            side: pl.side.clone(),
            grenade: pl.grenade.clone(),
            title: pl.title.clone(),
            destination_id,
            spawn_id,
            is_instant: pl.is_instant,
            throw_technique: pl.throw_technique.clone(),
            movement: pl.movement.clone(),
            timing: pl.timing.clone(),
            deployment_time_ms: pl.deployment_time_ms,
            difficulty: pl.difficulty,
            tactical_purpose: pl.tactical_purpose.clone(),
            common_mistakes: pl.common_mistakes.clone(),
            quality_notes: pl.quality_notes.clone(),
            variant_group: pl.variant_group.clone(),
            variant_notes: pl.variant_notes.clone(),
            setpos: pl.setpos.clone(),
            setang: pl.setang.clone(),
            categories: pl.categories.clone(),
            sources: pl.sources.clone(),
        };

        if let Some((_, local_updated)) = &existing {
            let newer = pl.updated_at.as_deref().map(|u| u > local_updated.as_str()).unwrap_or(false);
            if !newer {
                res.duplicates += 1;
                return Ok(());
            }
        } else if let (Some(t), Some(a)) = (
            super::lineups::parse_setpos(pl.setpos.as_deref()),
            super::lineups::parse_setang(pl.setang.as_deref()),
        ) {
            let c = self.conn();
            let mut st = c.prepare(
                "SELECT title, throw_x, throw_y, throw_z, pitch, yaw FROM lineups
                 WHERE map_id=?1 AND grenade=?2 AND throw_x IS NOT NULL AND pitch IS NOT NULL",
            )?;
            let rows = st.query_map(params![pl.map_id, pl.grenade], |r| {
                Ok((r.get::<_, String>(0)?, (r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))
            })?;
            for row in rows {
                let (title, g) = row?;
                if is_geometric_duplicate((t.0, t.1, t.2, a.0, a.1), g) {
                    res.duplicates += 1;
                    res.warnings.push(format!("\"{}\" looks identical to existing \"{title}\"; skipped", pl.title));
                    return Ok(());
                }
            }
        }

        let id = self.upsert_lineup(&input, "pack", &pl.status)?;
        {
            let c = self.conn();
            let version = c
                .query_row("SELECT current_version_id FROM maps WHERE id=?1", [&pl.map_id], |r| r.get::<_, Option<i64>>(0))?;
            c.execute(
                "UPDATE lineups SET status=?2, verified_at=?3, verified_by=CASE WHEN ?2='verified' THEN 'community' END,
                   map_version_id=COALESCE(map_version_id, ?4) WHERE id=?1",
                params![id, pl.status, pl.verified_at, version],
            )?;
            c.execute("DELETE FROM media WHERE lineup_id=?1 AND origin='pack'", [id])?;
        }
        for m in &pl.media {
            let rel = safe_relative(&m.file)?;
            let src = base.join(rel);
            if !src.exists() {
                res.warnings.push(format!("{}: missing media file {}", pl.title, m.file));
                continue;
            }
            self.add_media(id, &m.kind, &src, "pack", m.attribution.as_deref(), m.license.as_deref())?;
            res.media_copied += 1;
        }
        if existing.is_some() {
            res.updated += 1;
        } else {
            res.added += 1;
        }
        Ok(())
    }

    /// Export lineups (all, or one map, or only the user's own) to `dir`.
    pub fn export_pack(&self, dir: &Path, name: &str, map_id: Option<&str>, user_only: bool) -> AppResult<usize> {
        std::fs::create_dir_all(dir.join("media"))?;
        let lineups = self.list_lineups(&LineupFilter {
            map_id: map_id.map(str::to_string),
            user_only: Some(user_only),
            ..Default::default()
        })?;
        let mut pack = Pack {
            format: PACK_FORMAT.into(),
            version: PACK_VERSION,
            name: name.into(),
            description: None,
            created_at: Some(now()),
            destinations: vec![],
            spawns: vec![],
            lineups: vec![],
            observations: vec![],
        };
        let mut maps: Vec<String> = lineups.iter().map(|l| l.map_id.clone()).collect();
        maps.sort();
        maps.dedup();
        for m in &maps {
            for d in self.list_destinations(m)? {
                pack.destinations.push(PackDestination { map_id: d.map_id, name: d.name, area: d.area, description: d.description });
            }
            for s in self.list_spawns(m, None)? {
                pack.spawns.push(PackSpawn { map_id: s.map_id, side: s.side, spawn_number: s.spawn_number, label: s.label,
                    pos_x: s.pos_x, pos_y: s.pos_y, pos_z: s.pos_z, yaw: s.yaw });
            }
        }
        for l in &lineups {
            let d = self.get_lineup(l.id)?;
            let mut media = vec![];
            for m in &d.media {
                let src = Path::new(&m.path);
                if let Some(fname) = src.file_name() {
                    let rel = format!("media/{}", fname.to_string_lossy());
                    std::fs::copy(src, dir.join(&rel))?;
                    media.push(PackMedia { kind: m.kind.clone(), file: rel, attribution: m.attribution.clone(), license: m.license.clone() });
                }
            }
            for mut o in d.observations.clone() {
                o.id = None;
                o.lineup_uuid = Some(l.uuid.clone());
                pack.observations.push(o);
            }
            let status = match l.status.as_str() {
                "verified" | "recreated" | "observed" => l.status.clone(),
                _ => "recreated".into(),
            };
            pack.lineups.push(PackLineup {
                uuid: l.uuid.clone(),
                map_id: l.map_id.clone(),
                side: l.side.clone(),
                grenade: l.grenade.clone(),
                title: l.title.clone(),
                destination: l.destination_name.clone(),
                spawn_number: l.spawn_number,
                is_instant: l.is_instant,
                throw_technique: l.throw_technique.clone(),
                movement: l.movement.clone(),
                timing: d.timing.clone(),
                deployment_time_ms: d.deployment_time_ms,
                difficulty: l.difficulty,
                tactical_purpose: d.tactical_purpose.clone(),
                common_mistakes: d.common_mistakes.clone(),
                quality_notes: d.quality_notes.clone(),
                variant_group: d.variant_group.clone(),
                variant_notes: d.variant_notes.clone(),
                setpos: d.setpos.clone(),
                setang: d.setang.clone(),
                status,
                verified_at: d.verified_at.clone(),
                categories: l.categories.clone(),
                sources: d.sources.iter().map(|s| SourceRef { id: None, ..s.clone() }).collect(),
                media,
                updated_at: Some(d.updated_at.clone()),
            });
        }
        std::fs::write(dir.join(PACK_FILE), serde_json::to_string_pretty(&pack)?)?;
        Ok(pack.lineups.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_db;

    #[test]
    fn duplicate_geometry() {
        assert!(is_geometric_duplicate((0.0, 0.0, 0.0, -10.0, 179.8), (2.0, 2.0, 0.0, -10.2, -179.9)));
        assert!(!is_geometric_duplicate((0.0, 0.0, 0.0, -10.0, 90.0), (10.0, 0.0, 0.0, -10.0, 90.0)));
        assert!(!is_geometric_duplicate((0.0, 0.0, 0.0, -10.0, 90.0), (0.0, 0.0, 0.0, -12.0, 90.0)));
    }

    #[test]
    fn export_then_import_roundtrip_dedupes() {
        let (src, dir) = test_db();
        let s = src.upsert_spawn(&SpawnInput { id: None, map_id: "anubis".into(), side: "T".into(), spawn_number: 2,
            label: None, pos_x: None, pos_y: None, pos_z: None, yaw: None }, "user").unwrap();
        let d = src.upsert_destination(&DestinationInput { id: None, map_id: "anubis".into(), name: "TEST dest".into(),
            area: Some("A".into()), description: None }).unwrap();
        let id = src.upsert_lineup(&LineupInput { map_id: "anubis".into(), side: "T".into(), grenade: "smoke".into(),
            title: "TEST".into(), destination_id: Some(d), spawn_id: Some(s), is_instant: true,
            setpos: Some("setpos 1 2 3".into()), setang: Some("setang -5 90 0".into()), ..Default::default() },
            "user", "recreated").unwrap();
        let img = dir.path().join("a.jpg");
        std::fs::write(&img, [0xFF, 0xD8, 0xFF, 0xD9]).unwrap();
        src.add_media(id, "aim", &img, "user_import", None, None).unwrap();
        let out = dir.path().join("export");
        assert_eq!(src.export_pack(&out, "TEST pack", None, true).unwrap(), 1);

        let (dst, _d2) = test_db();
        let r = dst.import_pack(&out.join(PACK_FILE)).unwrap();
        assert_eq!((r.added, r.duplicates, r.media_copied), (1, 0, 1), "{:?}", r.warnings);
        let l = &dst.list_lineups(&LineupFilter::default()).unwrap()[0];
        assert_eq!(l.spawn_number, Some(2));
        assert_eq!(l.origin, "pack");
        assert!(l.aim_image.is_some());
        // Same pack again: nothing new.
        let r2 = dst.import_pack(&out.join(PACK_FILE)).unwrap();
        assert_eq!((r2.added, r2.duplicates), (0, 1));
        assert_eq!(dst.update_history(10).unwrap().len(), 2);
    }

    #[test]
    fn rejects_bad_packs() {
        let (db, dir) = test_db();
        let p = dir.path().join("p.json");
        std::fs::write(&p, r#"{"format":"other","version":1,"name":"x"}"#).unwrap();
        assert!(db.import_pack(&p).is_err());
        std::fs::write(&p, r#"{"format":"smokelab-pack","version":99,"name":"x"}"#).unwrap();
        assert!(db.import_pack(&p).is_err());
        assert!(safe_relative("../etc/passwd").is_err());
        assert!(safe_relative("/abs").is_err());
        assert!(safe_relative("media/a.png").is_ok());
    }
}
