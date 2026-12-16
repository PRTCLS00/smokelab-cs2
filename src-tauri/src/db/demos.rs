//! Store the result of a parsed pro demo: one pro_observations row per throw,
//! demo spawns, and candidate lineups ("Seen in pro demo") with setpos/setang.
use super::{now, Db};
use crate::demo::{self, DemoAnalysis, Geometry, Throw};
use crate::error::{AppError, AppResult};
use crate::models::*;
use rusqlite::{params, OptionalExtension, Transaction};
use std::collections::HashMap;

/// Two spawn positions closer than this are the same spawn.
const SAME_SPAWN: f64 = 16.0;
/// Bump when the parser reads demos differently enough that old imports
/// should be replaced when the same file is imported again.
/// 2: grenade paths, landing height (elevated smokes), map outline.
pub const PARSER_VERSION: i64 = 2;

const TECHNIQUES: &[&str] = &[
    "left_click", "right_click", "left_right_click", "jump_throw", "run_jump_throw", "walk_jump_throw",
    "run_throw", "walk_throw", "crouch_throw", "crouch_jump_throw", "other",
];

fn clean(s: &Option<String>) -> Option<String> {
    s.as_ref().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn validate_meta(m: &DemoMeta) -> AppResult<DemoMeta> {
    let match_date = clean(&m.match_date);
    if let Some(d) = &match_date {
        if chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_err() {
            return Err(AppError::invalid(format!("match date must look like 2026-12-01, got {d}")));
        }
    }
    let source_url = clean(&m.source_url);
    if let Some(u) = &source_url {
        if !(u.starts_with("https://") || u.starts_with("http://")) {
            return Err(AppError::invalid("source URL must start with https://"));
        }
    }
    Ok(DemoMeta { tournament: clean(&m.tournament), match_date, source_url })
}

struct Candidate {
    id: i64,
    geom: Geometry,
}

impl Db {
    /// Where players walked on a map, from every parsed demo.
    pub fn map_outline(&self, map_id: &str) -> AppResult<Vec<crate::demo::extract::MapCell>> {
        let c = self.conn();
        let mut st = c.prepare("SELECT cx, cy, z, COALESCE(place,'') FROM map_cells WHERE map_id=?1 ORDER BY z")?;
        let rows = st.query_map([map_id], |r| {
            Ok(crate::demo::extract::MapCell { x: r.get(0)?, y: r.get(1)?, z: r.get(2)?, place: r.get(3)? })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Turn a single pro throw into a candidate lineup (for throws kept as
    /// observations only). Returns the lineup id.
    pub fn promote_observation(&self, obs_id: i64) -> AppResult<i64> {
        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        let row = tx
            .query_row(
                "SELECT map_id, side, grenade, player, throw_x, throw_y, throw_z, pitch, yaw, land_x, land_y, land_z,
                        technique, airborne, crouched, speed, throw_place, land_place, land_elevation, lineup_id, round_number, tick
                 FROM pro_observations WHERE id=?1",
                [obs_id],
                |r| {
                    let f = |i: usize| -> rusqlite::Result<Option<f32>> { Ok(r.get::<_, Option<f64>>(i)?.map(|v| v as f32)) };
                    let land = match (f(9)?, f(10)?, f(11)?) {
                        (Some(x), Some(y), Some(z)) => Some([x, y, z]),
                        _ => None,
                    };
                    let stand = [f(4)?.unwrap_or(0.0), f(5)?.unwrap_or(0.0), f(6)?.unwrap_or(0.0)];
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, Option<i64>>(19)?,
                        Throw {
                            round: r.get::<_, Option<i32>>(20)?.unwrap_or(0),
                            tick: r.get::<_, Option<i32>>(21)?.unwrap_or(0),
                            secs_after_freeze_end: None,
                            player: r.get(3)?,
                            steam_id: None,
                            team: None,
                            opponent: None,
                            side: r.get::<_, Option<String>>(1)?.unwrap_or_else(|| "T".into()),
                            grenade: r.get(2)?,
                            release: stand,
                            stand,
                            pitch: f(7)?.unwrap_or(0.0),
                            yaw: f(8)?.unwrap_or(0.0),
                            airborne: r.get::<_, Option<i64>>(13)?.unwrap_or(0) != 0,
                            crouched: r.get::<_, Option<i64>>(14)?.unwrap_or(0) != 0,
                            walking: false,
                            speed: f(15)?.unwrap_or(0.0),
                            launch_speed: None,
                            throw_strength: None,
                            technique: r.get(12)?,
                            land,
                            detonate_tick: None,
                            throw_place: r.get(16)?,
                            land_place: r.get(17)?,
                            land_elevation: f(18)?,
                            trajectory: vec![],
                            spawn_index: None,
                            spawn_distance: None,
                        },
                    ))
                },
            )
            .optional()?
            .ok_or_else(|| AppError::NotFound(format!("pro throw {obs_id}")))?;
        let (map_id, existing, t) = row;
        if let Some(id) = existing {
            return Ok(id);
        }
        let mut cache = HashMap::new();
        let dest = match &t.land_place {
            Some(p) => Some(destination_for(&tx, &map_id, p, &mut cache)?),
            None => None,
        };
        let id = create_candidate(&tx, &map_id, &t, dest, None, &now())?;
        tx.execute("UPDATE pro_observations SET lineup_id=?2 WHERE id=?1", params![obs_id, id])?;
        tx.commit()?;
        Ok(id)
    }

    /// Id, parser version and typed-in details of an imported demo.
    pub fn stored_import(&self, sha256: &str) -> AppResult<Option<(i64, i64, DemoMeta)>> {
        Ok(self
            .conn()
            .query_row(
                "SELECT id, parser_version, tournament, match_date, source_url FROM demo_imports WHERE sha256=?1",
                [sha256],
                |r| Ok((r.get(0)?, r.get(1)?, DemoMeta { tournament: r.get(2)?, match_date: r.get(3)?, source_url: r.get(4)? })),
            )
            .optional()?)
    }

    /// Store one parsed demo. Re-importing the same file (same SHA-256) changes nothing,
    /// unless it was read by an older parser version: then it is replaced.
    pub fn import_demo(&self, a: &DemoAnalysis, meta: &DemoMeta) -> AppResult<DemoImportResult> {
        let meta = validate_meta(meta)?;
        let mut res = DemoImportResult {
            file_name: a.file_name.clone(),
            teams: a.teams.clone(),
            rounds: a.rounds.len() as i64,
            throws: a.throws.len() as i64,
            warnings: a.warnings.clone(),
            ..Default::default()
        };
        let map_id = self
            .map_id_for_internal(&a.map_name)?
            .ok_or_else(|| AppError::invalid(format!("map {} is not in SmokeLab's map list", a.map_name)))?;
        res.map_id = Some(map_id.clone());
        let mut meta = meta;
        if let Some((old_id, version, old_meta)) = self.stored_import(&a.sha256)? {
            if version >= PARSER_VERSION {
                res.already_imported = true;
                return Ok(res);
            }
            // Read by an older parser: replace it, keeping what the person typed in.
            meta = DemoMeta {
                tournament: meta.tournament.or(old_meta.tournament),
                match_date: meta.match_date.or(old_meta.match_date),
                source_url: meta.source_url.or(old_meta.source_url),
            };
            self.delete_demo_import(old_id)?;
            res.reparsed = true;
        }

        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        let ts = now();
        tx.execute(
            "INSERT INTO demo_imports (sha256, file_name, map_id, server_name, game_build, team_a, team_b, tournament,
               match_date, source_url, rounds, throws, imported_at, parser_version)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
            params![a.sha256, a.file_name, map_id, a.server_name, a.build_num, a.teams.first(), a.teams.get(1),
                meta.tournament, meta.match_date, meta.source_url, res.rounds, res.throws, ts, PARSER_VERSION],
        )?;
        let demo_id = tx.last_insert_rowid();
        res.demo_import_id = Some(demo_id);

        // Spawns and map outline.
        let spawn_ids = sync_spawns(&tx, &map_id, a, &mut res)?;
        {
            let mut st = tx.prepare(
                "INSERT OR IGNORE INTO map_cells (map_id, cx, cy, zb, z, place) VALUES (?1,?2,?3,?4,?5,?6)",
            )?;
            for c in &a.outline {
                st.execute(params![map_id, c.x, c.y, c.z.div_euclid(96), c.z, c.place])?;
            }
        }
        let spawn_number = |idx: Option<usize>| -> Option<(i64, i64)> { idx.and_then(|i| spawn_ids.get(i).copied()) };

        // Existing lineups to match against, per (side, grenade).
        let mut known: HashMap<(String, String), Vec<Candidate>> = HashMap::new();
        {
            let mut st = tx.prepare(
                "SELECT id, side, grenade, throw_x, throw_y, throw_z, pitch, yaw, land_x, land_y, land_z
                 FROM lineups WHERE map_id=?1 AND throw_x IS NOT NULL AND pitch IS NOT NULL AND status <> 'outdated'",
            )?;
            let rows = st.query_map([&map_id], |r| {
                let land = match (r.get::<_, Option<f64>>(8)?, r.get::<_, Option<f64>>(9)?, r.get::<_, Option<f64>>(10)?) {
                    (Some(x), Some(y), Some(z)) => Some([x as f32, y as f32, z as f32]),
                    _ => None,
                };
                Ok((
                    (r.get::<_, String>(1)?, r.get::<_, String>(2)?),
                    Candidate {
                        id: r.get(0)?,
                        geom: Geometry {
                            stand: [r.get::<_, f64>(3)? as f32, r.get::<_, f64>(4)? as f32, r.get::<_, f64>(5)? as f32],
                            pitch: r.get::<_, f64>(6)? as f32,
                            yaw: r.get::<_, f64>(7)? as f32,
                            land,
                        },
                    },
                ))
            })?;
            for row in rows {
                let (k, cand) = row?;
                known.entry(k).or_default().push(cand);
            }
        }

        let mut dest_cache: HashMap<String, i64> = HashMap::new();
        for t in &a.throws {
            let geom = Geometry::from(t);
            let key = (t.side.clone(), t.grenade.clone());
            let spawn = spawn_number(t.spawn_index);
            let instant = demo::is_instant(t) && spawn.is_some();
            if instant {
                res.instant_candidates += 1;
            }
            let existing = known
                .get(&key)
                .and_then(|v| v.iter().find(|c| demo::same_lineup(&c.geom, &geom)))
                .map(|c| c.id);
            let lineup_id = match existing {
                Some(id) => {
                    res.lineups_matched += 1;
                    let id = Some(id);
                    // A pro threw this from the spawn spot: make sure it's in the instant grid.
                    if instant {
                        tx.execute(
                            "UPDATE lineups SET is_instant=1, spawn_id=COALESCE(spawn_id, ?2) WHERE id=?1 AND origin='pro_demo'",
                            params![id, spawn.map(|s| s.0)],
                        )?;
                        tx.execute("INSERT OR IGNORE INTO lineup_categories (lineup_id, category) VALUES (?1,'instant')", [id])?;
                    }
                    id
                }
                None => {
                    // Moving throws seen once are usually reactive utility, not lineups:
                    // keep them as observations until a matching throw shows up again.
                    let twins = unlinked_twins(&tx, &map_id, t)?;
                    if demo::is_lineup_worthy(t) || !twins.is_empty() {
                        let dest = match &t.land_place {
                            Some(p) => Some(destination_for(&tx, &map_id, p, &mut dest_cache)?),
                            None => None,
                        };
                        let id = create_candidate(&tx, &map_id, t, dest, if instant { spawn } else { None }, &ts)?;
                        for o in twins {
                            tx.execute("UPDATE pro_observations SET lineup_id=?2 WHERE id=?1", params![o, id])?;
                        }
                        res.lineups_created += 1;
                        known.entry(key).or_default().push(Candidate { id, geom });
                        Some(id)
                    } else {
                        res.unlinked += 1;
                        None
                    }
                }
            };
            let n = tx.execute(
                "INSERT OR IGNORE INTO pro_observations (lineup_id, map_id, grenade, side, player, steam_id, team, opponent,
                   tournament, match_date, round_number, tick, throw_x, throw_y, throw_z, pitch, yaw, land_x, land_y, land_z,
                   demo_file, demo_sha256, source_url, imported_at, demo_import_id, technique, throw_strength, airborne,
                   crouched, speed, secs_after_freeze, flight_ms, throw_place, land_place, spawn_id, spawn_distance, game_build,
                   trajectory, land_elevation)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25,?26,
                   ?27,?28,?29,?30,?31,?32,?33,?34,?35,?36,?37,?38,?39)",
                params![
                    lineup_id, map_id, t.grenade, t.side, t.player, t.steam_id.map(|s| s.to_string()), t.team, t.opponent,
                    meta.tournament, meta.match_date, t.round, t.tick, t.stand[0], t.stand[1], t.stand[2], t.pitch, t.yaw,
                    t.land.map(|l| l[0]), t.land.map(|l| l[1]), t.land.map(|l| l[2]), a.file_name, a.sha256,
                    meta.source_url, ts, demo_id, t.technique, t.throw_strength, t.airborne as i64, t.crouched as i64,
                    t.speed, t.secs_after_freeze_end, t.flight_ms(a.tick_rate), t.throw_place, t.land_place,
                    spawn.map(|s| s.0), t.spawn_distance, a.build_num,
                    (!t.trajectory.is_empty()).then(|| serde_json::to_string(&t.trajectory).unwrap_or_default()),
                    t.land_elevation
                ],
            )?;
            res.observations_added += n as i64;
        }
        tx.execute(
            "UPDATE demo_imports SET spawns_added=?2, lineups_created=?3, lineups_matched=?4 WHERE id=?1",
            params![demo_id, res.spawns_added, res.lineups_created, res.lineups_matched],
        )?;
        tx.execute(
            "INSERT INTO update_history (kind, source, version, summary, added, updated, skipped, flagged, at)
             VALUES ('demo_import', ?1, ?2, ?3, ?4, ?5, 0, 0, ?6)",
            params![
                a.file_name,
                a.build_num.map(|b| format!("CS2 build {b}")),
                format!(
                    "Parsed {} ({}): {} pro throws, {} new candidate lineups, {} matched existing lineups, {} new spawns",
                    a.file_name,
                    if a.teams.len() == 2 { a.teams.join(" vs ") } else { map_id.clone() },
                    res.observations_added, res.lineups_created, res.lineups_matched, res.spawns_added
                ),
                res.lineups_created,
                res.lineups_matched,
                ts
            ],
        )?;
        tx.commit()?;
        Ok(res)
    }

    pub fn list_demo_imports(&self) -> AppResult<Vec<DemoImport>> {
        let c = self.conn();
        let mut st = c.prepare(
            "SELECT id, sha256, file_name, map_id, server_name, game_build, team_a, team_b, tournament, match_date,
                    source_url, rounds, throws, spawns_added, lineups_created, lineups_matched, imported_at
             FROM demo_imports ORDER BY COALESCE(match_date, imported_at) DESC, id DESC",
        )?;
        let rows = st.query_map([], |r| {
            Ok(DemoImport {
                id: r.get(0)?,
                sha256: r.get(1)?,
                file_name: r.get(2)?,
                map_id: r.get(3)?,
                server_name: r.get(4)?,
                game_build: r.get(5)?,
                team_a: r.get(6)?,
                team_b: r.get(7)?,
                tournament: r.get(8)?,
                match_date: r.get(9)?,
                source_url: r.get(10)?,
                rounds: r.get(11)?,
                throws: r.get(12)?,
                spawns_added: r.get(13)?,
                lineups_created: r.get(14)?,
                lineups_matched: r.get(15)?,
                imported_at: r.get(16)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Set tournament / date / URL for an imported demo (and its throws).
    pub fn set_demo_meta(&self, id: i64, meta: &DemoMeta) -> AppResult<()> {
        let m = validate_meta(meta)?;
        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        let n = tx.execute(
            "UPDATE demo_imports SET tournament=?2, match_date=?3, source_url=?4 WHERE id=?1",
            params![id, m.tournament, m.match_date, m.source_url],
        )?;
        if n == 0 {
            return Err(AppError::NotFound(format!("demo import {id}")));
        }
        tx.execute(
            "UPDATE pro_observations SET tournament=?2, match_date=?3, source_url=?4 WHERE demo_import_id=?1",
            params![id, m.tournament, m.match_date, m.source_url],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Remove a demo and its throws. Candidate lineups that only this demo
    /// produced, and that are still untouched ("Seen in pro demo", no media),
    /// are removed too. Lineups you recreated or verified always stay.
    pub fn delete_demo_import(&self, id: i64) -> AppResult<i64> {
        let c = self.conn();
        let tx = c.unchecked_transaction()?;
        let lineups: Vec<i64> = {
            let mut st = tx.prepare("SELECT DISTINCT lineup_id FROM pro_observations WHERE demo_import_id=?1 AND lineup_id IS NOT NULL")?;
            let v = st.query_map([id], |r| r.get(0))?.collect::<Result<_, _>>()?;
            v
        };
        tx.execute("DELETE FROM pro_observations WHERE demo_import_id=?1", [id])?;
        let mut removed = 0;
        for l in lineups {
            removed += tx.execute(
                "DELETE FROM lineups WHERE id=?1 AND origin='pro_demo' AND status='observed'
                   AND NOT EXISTS (SELECT 1 FROM pro_observations WHERE lineup_id=?1)
                   AND NOT EXISTS (SELECT 1 FROM media WHERE lineup_id=?1)
                   AND NOT EXISTS (SELECT 1 FROM personal_notes WHERE lineup_id=?1)
                   AND NOT EXISTS (SELECT 1 FROM favorites WHERE lineup_id=?1)
                   AND NOT EXISTS (SELECT 1 FROM attempts WHERE lineup_id=?1)",
                [l],
            )? as i64;
        }
        tx.execute("DELETE FROM demo_imports WHERE id=?1", [id])?;
        tx.commit()?;
        Ok(removed)
    }
}

/// Match demo spawns to stored spawns (by position) or add them. Returns, per
/// analysis spawn index, (spawn id, spawn number).
fn sync_spawns(tx: &Transaction, map_id: &str, a: &DemoAnalysis, res: &mut DemoImportResult) -> AppResult<Vec<(i64, i64)>> {
    let mut out = Vec::with_capacity(a.spawns.len());
    // New spawns get numbers in a stable order: by side, then north to south, then west to east.
    let mut order: Vec<usize> = (0..a.spawns.len()).collect();
    order.sort_by(|&i, &j| {
        let (p, q) = (&a.spawns[i], &a.spawns[j]);
        p.side.cmp(&q.side).then(q.y.total_cmp(&p.y)).then(p.x.total_cmp(&q.x))
    });
    let mut ids: HashMap<usize, (i64, i64)> = HashMap::new();
    for i in order {
        let s = &a.spawns[i];
        res.spawns_seen += 1;
        let existing: Option<(i64, i64)> = {
            let mut st = tx.prepare(
                "SELECT id, spawn_number, pos_x, pos_y, pos_z FROM spawns
                 WHERE map_id=?1 AND side=?2 AND pos_x IS NOT NULL AND pos_y IS NOT NULL AND pos_z IS NOT NULL",
            )?;
            let rows = st.query_map(params![map_id, s.side], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, f64>(2)?, r.get::<_, f64>(3)?, r.get::<_, f64>(4)?))
            })?;
            let mut found = None;
            for row in rows {
                let (id, num, x, y, z) = row?;
                let d = ((x - s.x as f64).powi(2) + (y - s.y as f64).powi(2) + (z - s.z as f64).powi(2)).sqrt();
                if d < SAME_SPAWN {
                    found = Some((id, num));
                    break;
                }
            }
            found
        };
        let entry = match existing {
            Some(e) => {
                // A re-read file was counted the first time.
                if !res.reparsed {
                    tx.execute("UPDATE spawns SET demo_sightings = demo_sightings + ?2 WHERE id=?1", params![e.0, s.sightings])?;
                }
                e
            }
            None => {
                let num: i64 = tx.query_row(
                    "SELECT COALESCE(max(spawn_number), 0) + 1 FROM spawns WHERE map_id=?1 AND side=?2",
                    params![map_id, s.side],
                    |r| r.get(0),
                )?;
                tx.execute(
                    "INSERT INTO spawns (map_id, side, spawn_number, pos_x, pos_y, pos_z, origin, created_at, demo_sightings)
                     VALUES (?1,?2,?3,?4,?5,?6,'demo',?7,?8)",
                    params![map_id, s.side, num, s.x, s.y, s.z, now(), s.sightings],
                )?;
                res.spawns_added += 1;
                (tx.last_insert_rowid(), num)
            }
        };
        ids.insert(i, entry);
    }
    for i in 0..a.spawns.len() {
        out.push(ids[&i]);
    }
    Ok(out)
}

/// Earlier throws (not yet part of any lineup) with the same geometry.
fn unlinked_twins(tx: &Transaction, map_id: &str, t: &Throw) -> AppResult<Vec<i64>> {
    let g = Geometry::from(t);
    let mut st = tx.prepare(
        "SELECT id, throw_x, throw_y, throw_z, pitch, yaw, land_x, land_y, land_z FROM pro_observations
         WHERE map_id=?1 AND side=?2 AND grenade=?3 AND lineup_id IS NULL
           AND throw_x BETWEEN ?4 - 30 AND ?4 + 30 AND throw_y BETWEEN ?5 - 30 AND ?5 + 30",
    )?;
    let rows = st.query_map(params![map_id, t.side, t.grenade, t.stand[0], t.stand[1]], |r| {
        let f = |i: usize| -> rusqlite::Result<Option<f32>> { Ok(r.get::<_, Option<f64>>(i)?.map(|v| v as f32)) };
        let land = match (f(6)?, f(7)?, f(8)?) {
            (Some(x), Some(y), Some(z)) => Some([x, y, z]),
            _ => None,
        };
        Ok((
            r.get::<_, i64>(0)?,
            Geometry {
                stand: [f(1)?.unwrap_or(f32::NAN), f(2)?.unwrap_or(f32::NAN), f(3)?.unwrap_or(f32::NAN)],
                pitch: f(4)?.unwrap_or(f32::NAN),
                yaw: f(5)?.unwrap_or(f32::NAN),
                land,
            },
        ))
    })?;
    let mut out = vec![];
    for row in rows {
        let (id, other) = row?;
        if demo::same_lineup(&g, &other) {
            out.push(id);
        }
    }
    Ok(out)
}

/// Destination named after the Valve nav place where the grenade landed.
fn destination_for(tx: &Transaction, map_id: &str, place: &str, cache: &mut HashMap<String, i64>) -> AppResult<i64> {
    let name = demo::pretty_place(place);
    if let Some(id) = cache.get(&name) {
        return Ok(*id);
    }
    tx.execute(
        "INSERT INTO destinations (map_id, name, description, created_at) VALUES (?1,?2,?3,?4)
         ON CONFLICT(map_id, name) DO NOTHING",
        params![
            map_id,
            name,
            format!("Created from pro demo landings. \"{place}\" is the game's own area name; rename or split it for a more precise spot."),
            now()
        ],
    )?;
    let id: i64 = tx.query_row("SELECT id FROM destinations WHERE map_id=?1 AND name=?2", params![map_id, name], |r| r.get(0))?;
    cache.insert(name, id);
    Ok(id)
}

fn create_candidate(
    tx: &Transaction,
    map_id: &str,
    t: &Throw,
    destination_id: Option<i64>,
    spawn: Option<(i64, i64)>,
    ts: &str,
) -> AppResult<i64> {
    let title = demo::candidate_title(t, spawn.map(|s| s.1));
    let setpos = format!("setpos {:.2} {:.2} {:.2}", t.stand[0], t.stand[1], t.stand[2]);
    let setang = format!("setang {:.2} {:.2} 0", t.pitch, t.yaw);
    let technique = t.technique.as_deref().filter(|x| TECHNIQUES.contains(x));
    let variant_group = t.land_place.as_ref().map(|p| format!("demo:{map_id}:{}:{}:{p}", t.side, t.grenade));
    let instant = spawn.is_some();
    tx.execute(
        "INSERT INTO lineups (uuid, map_id, side, grenade, title, destination_id, spawn_id, is_instant, throw_technique,
           movement, variant_group, setpos, setang, throw_x, throw_y, throw_z, pitch, yaw, land_x, land_y, land_z,
           quality_notes, status, origin, created_at, updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?23,'observed','pro_demo',?22,?22)",
        params![
            uuid::Uuid::new_v4().to_string(), map_id, t.side, t.grenade, title, destination_id, spawn.map(|s| s.0),
            instant as i64, technique, demo::movement_note(t), variant_group, setpos, setang,
            t.stand[0], t.stand[1], t.stand[2], t.pitch, t.yaw,
            t.land.map(|l| l[0]), t.land.map(|l| l[1]), t.land.map(|l| l[2]), ts, demo::quality_note(t)
        ],
    )?;
    let id = tx.last_insert_rowid();
    let mut cats: Vec<&str> = vec![];
    if instant {
        cats.push("instant");
    }
    if demo::is_elevated_smoke(t) {
        cats.push("waterfall");
    }
    match t.grenade.as_str() {
        "molotov" => cats.push("molotov"),
        "incendiary" => cats.push("incendiary"),
        "he" => cats.push("he"),
        _ => {}
    }
    for c in cats {
        tx.execute("INSERT INTO lineup_categories (lineup_id, category) VALUES (?1,?2)", params![id, c])?;
    }
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_db;
    use crate::demo::extract::{RoundInfo, SpawnPoint};

    fn throw(player: &str, round: i32, tick: i32, stand: [f32; 3], pitch: f32, yaw: f32, spawn: Option<usize>) -> Throw {
        Throw {
            round,
            tick,
            secs_after_freeze_end: Some(0.3),
            player: player.into(),
            steam_id: Some(76561190000000000 + round as u64),
            team: Some("Team A".into()),
            opponent: Some("Team B".into()),
            side: "T".into(),
            grenade: "smoke".into(),
            release: stand,
            stand,
            pitch,
            yaw,
            airborne: true,
            crouched: false,
            walking: false,
            speed: 0.0,
            launch_speed: None,
            throw_strength: None,
            technique: Some("jump_throw".into()),
            land: Some([-1200.0, -630.0, -166.0]),
            detonate_tick: Some(tick + 500),
            throw_place: Some("TSpawn".into()),
            land_place: Some("SnipersNest".into()),
            land_elevation: Some(0.0),
            trajectory: vec![],
            spawn_index: spawn,
            spawn_distance: spawn.map(|_| 0.0),
        }
    }

    fn analysis(sha: &str, throws: Vec<Throw>) -> DemoAnalysis {
        DemoAnalysis {
            file_name: format!("{sha}.dem"),
            sha256: sha.into(),
            map_name: "de_mirage".into(),
            server_name: Some("test".into()),
            build_num: Some(10772),
            patch_version: None,
            tick_rate: 64.0,
            playback_ticks: None,
            teams: vec!["Team A".into(), "Team B".into()],
            rounds: vec![RoundInfo { number: 1, start_tick: Some(0), freeze_end_tick: Some(10), end_tick: 1000, winner_side: "terrorist".into() }],
            spawns: vec![
                SpawnPoint { side: "T".into(), x: 1216.0, y: -16.0, z: -164.0, sightings: 3 },
                SpawnPoint { side: "T".into(), x: 1296.0, y: 32.0, z: -168.0, sightings: 2 },
            ],
            throws,
            warnings: vec![],
            outline: vec![],
        }
    }

    #[test]
    fn import_groups_throws_and_is_idempotent() {
        let (db, _d) = test_db();
        let a = analysis(
            "aaa",
            vec![
                throw("s1zzi", 4, 100, [1216.0, -16.0, -164.0], -43.50, -166.53, Some(0)),
                throw("npl", 11, 200, [1216.0, -16.0, -164.0], -44.07, -166.34, Some(0)),
                throw("ZywOo", 18, 300, [1296.0, 32.0, -168.0], -29.74, -165.98, Some(1)),
            ],
        );
        let meta = DemoMeta { tournament: Some("Test Cup".into()), match_date: Some("2026-12-01".into()), source_url: None };
        let r = db.import_demo(&a, &meta).unwrap();
        assert_eq!((r.observations_added, r.lineups_created, r.lineups_matched, r.spawns_added), (3, 2, 1, 2));
        assert_eq!(r.instant_candidates, 3);

        let grid = db.instant_grid("mirage", "T").unwrap();
        assert_eq!(grid.spawns.len(), 2);
        assert_eq!(grid.lineups.len(), 2);
        assert!(grid.lineups.iter().all(|l| l.status == "observed" && l.is_instant));
        let two = grid.lineups.iter().find(|l| l.pro_observation_count == 2).unwrap();
        assert_eq!(two.destination_name.as_deref(), Some("Snipers Nest"));
        let detail = db.get_lineup(two.id).unwrap();
        assert_eq!(detail.setpos.as_deref(), Some("setpos 1216.00 -16.00 -164.00"));
        assert_eq!(detail.setang.as_deref(), Some("setang -43.50 -166.53 0"));
        assert_eq!(detail.observations.len(), 2);
        assert_eq!(detail.observations[0].tournament.as_deref(), Some("Test Cup"));

        // Same file again: nothing changes.
        let again = db.import_demo(&a, &meta).unwrap();
        assert!(again.already_imported);
        let n: i64 = db.conn().query_row("SELECT count(*) FROM pro_observations", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 3);

        // Read by an older parser: importing it again replaces it and keeps the typed-in details.
        db.conn().execute("UPDATE demo_imports SET parser_version=1", []).unwrap();
        let re = db.import_demo(&a, &DemoMeta::default()).unwrap();
        assert!(re.reparsed && !re.already_imported);
        assert_eq!(re.observations_added, 3);
        let imports = db.list_demo_imports().unwrap();
        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].tournament.as_deref(), Some("Test Cup"));
        assert_eq!(db.instant_grid("mirage", "T").unwrap().lineups.len(), 2);

        // A second demo with the same lineup matches it and reuses the spawn.
        let b = analysis("bbb", vec![throw("apEX", 17, 400, [1216.5, -16.0, -164.0], -43.8, -166.4, Some(0))]);
        let r2 = db.import_demo(&b, &DemoMeta::default()).unwrap();
        assert_eq!((r2.lineups_created, r2.lineups_matched, r2.spawns_added), (0, 1, 0));
        let sightings: i64 = db.conn().query_row("SELECT demo_sightings FROM spawns WHERE spawn_number=2 AND side='T'", [], |r| r.get(0)).unwrap();
        assert_eq!(sightings, 6);

        // Removing the first demo keeps the lineup still backed by the second.
        let removed = db.delete_demo_import(r.demo_import_id.unwrap()).unwrap();
        assert_eq!(removed, 1);
        let left: i64 = db.conn().query_row("SELECT count(*) FROM lineups", [], |r| r.get(0)).unwrap();
        assert_eq!(left, 1);
    }

    #[test]
    fn verified_lineups_gain_pro_usage_and_are_never_deleted() {
        let (db, _d) = test_db();
        let id = db
            .upsert_lineup(
                &LineupInput {
                    map_id: "mirage".into(),
                    side: "T".into(),
                    grenade: "smoke".into(),
                    title: "My window smoke".into(),
                    setpos: Some("setpos 1216 -16 -164".into()),
                    setang: Some("setang -43.6 -166.5 0".into()),
                    ..Default::default()
                },
                "user",
                "verified",
            )
            .unwrap();
        let a = analysis("ccc", vec![throw("s1zzi", 4, 100, [1216.0, -16.0, -164.0], -43.50, -166.53, Some(0))]);
        let r = db.import_demo(&a, &DemoMeta::default()).unwrap();
        assert_eq!((r.lineups_created, r.lineups_matched), (0, 1));
        assert_eq!(db.get_summary(id).unwrap().pro_observation_count, 1);
        db.delete_demo_import(r.demo_import_id.unwrap()).unwrap();
        assert_eq!(db.get_summary(id).unwrap().status, "verified");
    }

    #[test]
    fn meta_is_validated_and_editable() {
        let (db, _d) = test_db();
        let a = analysis("ddd", vec![throw("x", 1, 100, [0.0, 0.0, 0.0], 0.0, 0.0, None)]);
        assert!(db.import_demo(&a, &DemoMeta { match_date: Some("yesterday".into()), ..Default::default() }).is_err());
        let r = db.import_demo(&a, &DemoMeta::default()).unwrap();
        let id = r.demo_import_id.unwrap();
        db.set_demo_meta(id, &DemoMeta { tournament: Some("Cup".into()), match_date: Some("2026-11-30".into()), source_url: Some("https://www.hltv.org/matches/1".into()) }).unwrap();
        let o = db.list_observations(Some("mirage"), false).unwrap();
        assert_eq!(o[0].match_date.as_deref(), Some("2026-11-30"));
        assert_eq!(db.list_demo_imports().unwrap()[0].tournament.as_deref(), Some("Cup"));
        // 90-day filter uses the match dates entered for demos.
        let within = |days| db.list_lineups(&LineupFilter { pro_within_days: Some(days), ..Default::default() }).unwrap().len();
        let today = chrono::Utc::now().date_naive();
        db.set_demo_meta(id, &DemoMeta { match_date: Some(today.format("%Y-%m-%d").to_string()), ..Default::default() }).unwrap();
        assert_eq!(within(90), 1);
        let old = today - chrono::Duration::days(200);
        db.set_demo_meta(id, &DemoMeta { match_date: Some(old.format("%Y-%m-%d").to_string()), ..Default::default() }).unwrap();
        assert_eq!(within(90), 0);
        // Not from the spawn spot -> not instant, no spawn link.
        let l = db.list_lineups(&LineupFilter::default()).unwrap();
        assert!(!l[0].is_instant);
    }

    #[test]
    fn moving_throws_need_a_second_sighting() {
        let (db, _d) = test_db();
        let mut a1 = throw("x", 3, 100, [-500.0, 200.0, -160.0], -20.0, 45.0, None);
        a1.speed = 240.0;
        a1.airborne = false;
        let mut other = a1.clone();
        other.pitch = -5.0; // different aim
        other.tick = 150;
        let r = db.import_demo(&analysis("m1", vec![a1.clone(), other]), &DemoMeta::default()).unwrap();
        assert_eq!((r.lineups_created, r.unlinked), (0, 2));
        let mut a2 = a1.clone();
        a2.tick = 900;
        let r2 = db.import_demo(&analysis("m2", vec![a2]), &DemoMeta::default()).unwrap();
        assert_eq!((r2.lineups_created, r2.unlinked), (1, 0));
        let l = db.list_lineups(&LineupFilter::default()).unwrap();
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].pro_observation_count, 2);
        let left = db.list_observations(Some("mirage"), true).unwrap();
        assert_eq!(left.len(), 1);
        // Any single throw can be turned into a lineup by hand.
        let id = db.promote_observation(left[0].id.unwrap()).unwrap();
        assert_eq!(db.get_summary(id).unwrap().pro_observation_count, 1);
        assert!(db.list_observations(Some("mirage"), true).unwrap().is_empty());
    }

    #[test]
    fn unknown_map_is_rejected() {
        let (db, _d) = test_db();
        let mut a = analysis("eee", vec![]);
        a.map_name = "de_somethingnew".into();
        assert!(db.import_demo(&a, &DemoMeta::default()).is_err());
    }
}
