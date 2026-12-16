//! Read one recorded CS2 demo (`.dem`) and pull out every grenade throw and
//! the round-start spawn positions.
//!
//! Everything here comes straight from the recorded demo: player names, Steam
//! ids, team (clan) names as set by the tournament server, positions, view
//! angles, movement state and grenade trajectories. Nothing is guessed. Fields
//! the demo does not carry (tournament, match date, source URL) are left for
//! the person to supply at import.
//!
//! Parsing uses the MIT-licensed `awpy` crate. It only ever reads a file on
//! disk; it never touches a running game.

use awpy::{cell_to_world, Parser};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::Path;

/// Units are Hammer units; angles are degrees; ticks are demo ticks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoAnalysis {
    pub file_name: String,
    pub sha256: String,
    pub map_name: String,
    pub server_name: Option<String>,
    pub build_num: Option<i32>,
    pub patch_version: Option<i32>,
    pub tick_rate: f32,
    pub playback_ticks: Option<i32>,
    pub teams: Vec<String>,
    pub rounds: Vec<RoundInfo>,
    pub spawns: Vec<SpawnPoint>,
    pub throws: Vec<Throw>,
    pub warnings: Vec<String>,
    /// Map outline from player positions (see `MapCell`).
    #[serde(default)]
    pub outline: Vec<MapCell>,
}

/// One 32x32 unit square of floor players walked on (cell coordinates:
/// world x / 32, world y / 32), with average height and nav place name.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapCell {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub place: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundInfo {
    pub number: i32,
    pub start_tick: Option<i32>,
    pub freeze_end_tick: Option<i32>,
    pub end_tick: i32,
    pub winner_side: String,
}

/// A spawn position, read from every player's position at the last tick of
/// freeze time (players cannot move during freeze time).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnPoint {
    pub side: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// How many player-rounds started on this spot in this demo.
    pub sightings: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Throw {
    pub round: i32,
    pub tick: i32,
    /// Seconds between the end of freeze time and the release.
    pub secs_after_freeze_end: Option<f32>,
    pub player: String,
    pub steam_id: Option<u64>,
    pub team: Option<String>,
    pub opponent: Option<String>,
    /// "T" or "CT"
    pub side: String,
    /// smoke | flash | molotov | incendiary | he | decoy
    pub grenade: String,
    /// Player origin (feet) at release.
    pub release: [f32; 3],
    /// Last on-ground origin before release. Equal to `release` for ground
    /// throws; for jump throws it is where the jump started. Used for setpos.
    pub stand: [f32; 3],
    pub pitch: f32,
    pub yaw: f32,
    pub airborne: bool,
    pub crouched: bool,
    pub walking: bool,
    /// Horizontal player speed at release (u/s).
    pub speed: f32,
    /// Grenade launch speed relative to the player (u/s), from its first two
    /// trajectory samples.
    pub launch_speed: Option<f32>,
    /// left_click | left_right_click | right_click when the launch speed
    /// clearly matches one throw strength, else None.
    pub throw_strength: Option<String>,
    /// Movement-based technique (jump_throw, run_throw...), or the throw
    /// strength for a standing throw, or None when unclear.
    pub technique: Option<String>,
    pub land: Option<[f32; 3]>,
    pub detonate_tick: Option<i32>,
    /// Valve nav place names ("TSpawn", "TopofMid"...), taken from player
    /// positions recorded in the same demo.
    pub throw_place: Option<String>,
    pub land_place: Option<String>,
    /// Height of the landing point above the walkable floor directly below it.
    /// A smoke that settles on top of a door frame or ledge (waterfall smoke)
    /// has a large value; one on the ground is near 0.
    #[serde(default)]
    pub land_elevation: Option<f32>,
    /// Recorded grenade path, about every 8 ticks, rounded to whole units.
    #[serde(default)]
    pub trajectory: Vec<[i32; 3]>,
    /// Index into `DemoAnalysis::spawns` of the thrower's spawn this round.
    pub spawn_index: Option<usize>,
    /// Distance from that spawn to `stand`.
    pub spawn_distance: Option<f32>,
}

impl Throw {
    /// Release to detonation (smoke pop, fire start, flash/HE burst), in ms.
    pub fn flight_ms(&self, tick_rate: f32) -> Option<i64> {
        self.detonate_tick.map(|d| ((d - self.tick) as f32 * 1000.0 / tick_rate).round() as i64)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DemoError {
    #[error("could not read demo: {0}")]
    Io(#[from] std::io::Error),
    #[error("could not parse demo: {0}")]
    Parse(String),
}

impl From<awpy::Error> for DemoError {
    fn from(e: awpy::Error) -> Self {
        DemoError::Parse(e.to_string())
    }
}

const ORIGIN: &str = "CBodyComponent.m_skeletonInstance.m_vecOrigin";
const PAWN: &str = "CCSPlayerPawn";
/// Ticks before each release that are sampled to find the jump start.
const PRE_WINDOW: i32 = 64;
/// A landing this many units above the floor below counts as elevated.
pub const ELEVATED_MIN: f32 = 48.0;

/// CS2 keeps CS:GO's grenade launch model: base speed 750 * 0.9 = 675 u/s,
/// scaled by (strength * 0.7 + 0.3) for strength 1 / 0.5 / 0 (left / both /
/// right click), plus 1.25x the player's velocity. Checked against real pro
/// demos: for throws made standing still, launch speeds cluster on these three
/// values. For moving throws the spread is wider, so strength is only
/// classified when the player is (nearly) still.
const STRENGTHS: [(&str, f32); 3] = [("left_click", 675.0), ("left_right_click", 438.75), ("right_click", 202.5)];

fn side_of(s: Option<&str>) -> Option<&'static str> {
    match s {
        Some("terrorist") => Some("T"),
        Some("counter-terrorist") => Some("CT"),
        _ => None,
    }
}

fn grenade_of_weapon(w: &str) -> Option<&'static str> {
    Some(match w.trim_start_matches("weapon_") {
        "smokegrenade" => "smoke",
        "flashbang" => "flash",
        "molotov" => "molotov",
        "incgrenade" => "incendiary",
        "hegrenade" => "he",
        "decoy" => "decoy",
        _ => return None,
    })
}

fn projectile_matches(grenade: &str, projectile: &str) -> bool {
    matches!(
        (grenade, projectile),
        ("smoke", "smoke") | ("flash", "flashbang") | ("molotov", "molotov") | ("incendiary", "molotov") | ("he", "he") | ("decoy", "decoy")
    )
}

pub fn sha256_file(path: &Path) -> Result<String, DemoError> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// One recorded trajectory of a grenade projectile.
struct Trajectory {
    steamid: Option<u64>,
    kind: String,
    entity: (i32, u32),
    start_tick: i32,
    first: (i32, [f32; 3]),
    second: Option<(i32, [f32; 3])>,
    last: (i32, [f32; 3]),
    /// Every recorded sample, in tick order.
    points: Vec<(i32, [f32; 3])>,
}

/// Nearest-neighbour lookup from world position to nav place name, built from
/// player positions sampled through the demo.
type PlaceCells = HashMap<(i32, i32), Vec<([f32; 3], u16)>>;

struct PlaceIndex {
    cells: PlaceCells,
    names: Vec<String>,
}

const PLACE_CELL: f32 = 128.0;

impl PlaceIndex {
    fn build(samples: Vec<([f32; 3], String)>) -> Self {
        let mut names: Vec<String> = vec![];
        let mut ids: HashMap<String, u16> = HashMap::new();
        let mut cells: PlaceCells = HashMap::new();
        for (p, name) in samples {
            let id = *ids.entry(name.clone()).or_insert_with(|| {
                names.push(name);
                (names.len() - 1) as u16
            });
            let key = ((p[0] / PLACE_CELL).floor() as i32, (p[1] / PLACE_CELL).floor() as i32);
            let cell = cells.entry(key).or_default();
            // Keep the index small: skip samples within 16u of one already kept.
            if !cell.iter().any(|(q, qid)| *qid == id && dist3(*q, p) < 16.0) {
                cell.push((p, id));
            }
        }
        PlaceIndex { cells, names }
    }

    /// Place of the nearest sample within `max` units. Height differences
    /// count double so that a landing on a roof doesn't take the street name.
    /// Falls back to a flat (x/y only) search for points in the air, such as
    /// flashbang detonations.
    fn lookup(&self, p: [f32; 3], max: f32) -> Option<String> {
        self.nearest(p, max, 2.0).or_else(|| self.nearest(p, max, 0.0))
    }

    /// The walkable floor directly under `p`: the highest player sample within
    /// `radius` (flat distance) that is not above `p`. Returns (place, floor z).
    fn floor_below(&self, p: [f32; 3], radius: f32) -> Option<(String, f32)> {
        let (cx, cy) = ((p[0] / PLACE_CELL).floor() as i32, (p[1] / PLACE_CELL).floor() as i32);
        let r = (radius / PLACE_CELL).ceil() as i32;
        let mut best: Option<(f32, u16)> = None;
        for dx in -r..=r {
            for dy in -r..=r {
                for (q, id) in self.cells.get(&(cx + dx, cy + dy)).into_iter().flatten() {
                    let flat = ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt();
                    if flat <= radius && q[2] <= p[2] + 16.0 && best.is_none_or(|(bz, _)| q[2] > bz) {
                        best = Some((q[2], *id));
                    }
                }
            }
        }
        best.map(|(z, id)| (self.names[id as usize].clone(), z))
    }

    /// Downsampled outline of everywhere players walked: one cell per 32u
    /// square and 96u height band, with its place name. Drawn as the map
    /// background on lineup pages (no Valve images needed).
    fn outline(&self) -> Vec<MapCell> {
        let mut seen: HashMap<(i32, i32, i32), (f32, f32, u16)> = HashMap::new();
        for pts in self.cells.values() {
            for (q, id) in pts {
                let key = ((q[0] / 32.0).floor() as i32, (q[1] / 32.0).floor() as i32, (q[2] / 96.0).floor() as i32);
                let e = seen.entry(key).or_insert((0.0, 0.0, *id));
                e.0 += q[2];
                e.1 += 1.0;
            }
        }
        let mut out: Vec<MapCell> = seen
            .into_iter()
            .map(|((x, y, _), (zs, n, id))| MapCell { x, y, z: (zs / n).round() as i32, place: self.names[id as usize].clone() })
            .collect();
        out.sort_by_key(|c| (c.z, c.x, c.y));
        out
    }

    fn nearest(&self, p: [f32; 3], max: f32, z_weight: f32) -> Option<String> {
        let (cx, cy) = ((p[0] / PLACE_CELL).floor() as i32, (p[1] / PLACE_CELL).floor() as i32);
        let r = (max / PLACE_CELL).ceil() as i32;
        let mut best: Option<(f32, u16)> = None;
        for dx in -r..=r {
            for dy in -r..=r {
                for (q, id) in self.cells.get(&(cx + dx, cy + dy)).into_iter().flatten() {
                    let d = ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) + (z_weight * (q[2] - p[2])).powi(2)).sqrt();
                    if d <= max && best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, *id));
                    }
                }
            }
        }
        best.map(|(_, id)| self.names[id as usize].clone())
    }
}

pub fn dist3(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn place_samples(parser: &Parser) -> Result<Vec<([f32; 3], String)>, DemoError> {
    let classes = HashSet::from([PAWN]);
    let mut out = vec![];
    let mut last = i32::MIN;
    parser.run_to_end_filtered(&classes, |ctx| {
        let tick = ctx.tick();
        if tick.saturating_sub(last) < 16 {
            return;
        }
        last = tick;
        let Some(ser) = ctx.serializers().get(PAWN) else { return };
        let k = |s: &str| ser.resolve_field_key(s);
        let place = k("m_szLastPlaceName");
        let cell = [k(&format!("{ORIGIN}.m_cellX")), k(&format!("{ORIGIN}.m_cellY")), k(&format!("{ORIGIN}.m_cellZ"))];
        let off = [k(&format!("{ORIGIN}.m_vecX")), k(&format!("{ORIGIN}.m_vecY")), k(&format!("{ORIGIN}.m_vecZ"))];
        if place.is_none() || off[0].is_none() {
            return;
        }
        for (_, e) in ctx.entities().iter() {
            if !e.active || e.class_name.as_ref() != PAWN {
                continue;
            }
            let Some(name) = e.get_string(place).filter(|n| !n.is_empty()) else { continue };
            if !off[0].is_some_and(|key| e.fields.contains_key(&key)) {
                continue;
            }
            let c = |i: usize| cell_to_world(e.get_i64(cell[i]) as i32, e.get_f32(off[i]));
            out.push(([c(0), c(1), c(2)], name));
        }
    })?;
    Ok(out)
}

/// Parse one demo file.
pub fn analyze(path: &Path) -> Result<DemoAnalysis, DemoError> {
    let sha256 = sha256_file(path)?;
    let parser = Parser::from_file(path)?;
    let header = parser.file_header()?;
    let info = parser.file_info().ok();
    let map_name = header.map_name.clone().unwrap_or_default();
    let mut warnings = vec![];
    let tick_rate = 64.0_f32;

    // Rounds (knife rounds are not real rounds).
    let rounds: Vec<RoundInfo> = parser
        .rounds()?
        .into_iter()
        .filter(|r| !r.is_knife_round)
        .map(|r| RoundInfo {
            number: r.round_num,
            start_tick: r.start_tick,
            freeze_end_tick: r.freeze_end_tick,
            end_tick: r.end_tick,
            winner_side: r.winner_side,
        })
        .collect();
    if rounds.is_empty() {
        warnings.push("no rounds found in this demo".into());
    }
    let round_of = |tick: i32| -> Option<&RoundInfo> {
        rounds
            .iter()
            .find(|r| tick >= r.start_tick.or(r.freeze_end_tick).unwrap_or(r.end_tick) && tick <= r.end_tick)
    };

    // Roster: Steam id -> team (clan) name as set by the server.
    let players = parser.players()?;
    let clan: HashMap<u64, String> = players
        .iter()
        .filter_map(|p| Some((p.steamid.filter(|s| *s != 0)?, p.team_clan_name.clone()?)))
        .collect();
    let mut teams: Vec<String> = clan.values().cloned().collect::<HashSet<_>>().into_iter().collect();
    teams.sort();
    if teams.len() != 2 {
        warnings.push(format!("expected 2 team names in the demo, found {}", teams.len()));
    }

    // Grenade releases (weapon_fire with a grenade).
    let shots: Vec<awpy::Shot> = parser
        .shots()?
        .into_iter()
        .filter(|s| grenade_of_weapon(&s.weapon).is_some())
        .collect();

    // Trajectories, keyed by entity + start.
    let mut trajs: Vec<Trajectory> = vec![];
    {
        let mut by_key: HashMap<(i32, u32, i32), usize> = HashMap::new();
        for g in parser.grenades()? {
            let key = (g.entity_id, g.entity_serial, g.start_tick);
            let p = [g.x, g.y, g.z];
            match by_key.get(&key) {
                Some(&i) => {
                    let t = &mut trajs[i];
                    if t.second.is_none() && g.tick > t.first.0 {
                        t.second = Some((g.tick, p));
                    }
                    if g.tick >= t.last.0 {
                        t.last = (g.tick, p);
                    }
                    t.points.push((g.tick, p));
                }
                None => {
                    by_key.insert(key, trajs.len());
                    trajs.push(Trajectory {
                        steamid: g.thrower_steamid,
                        kind: g.grenade_type.clone(),
                        entity: (g.entity_id, g.entity_serial),
                        start_tick: g.start_tick,
                        first: (g.tick, p),
                        second: None,
                        last: (g.tick, p),
                        points: vec![(g.tick, p)],
                    });
                }
            }
        }
    }
    let smokes = parser.smokes()?;
    let fires = parser.fires()?;

    // Player state: last tick of each freeze time (spawns) and the window
    // before each release (jump start, movement).
    let mut ticks: HashSet<i32> = HashSet::new();
    for r in &rounds {
        if let Some(f) = r.freeze_end_tick {
            ticks.insert(f - 1);
        }
    }
    for s in &shots {
        for t in (s.tick - PRE_WINDOW..=s.tick).step_by(2) {
            ticks.insert(t);
        }
        ticks.insert(s.tick);
    }
    let (lo, hi) = (ticks.iter().min().copied().unwrap_or(0), ticks.iter().max().copied().unwrap_or(0));
    let mut states: HashMap<(i32, u64), awpy::PlayerState> = HashMap::new();
    if !ticks.is_empty() {
        for st in parser.snapshots_query(None, &ticks, lo, hi)? {
            if let Some(id) = st.steamid {
                states.insert((st.tick, id), st);
            }
        }
    }

    // Spawns, clustered per side across rounds.
    let mut spawns: Vec<SpawnPoint> = vec![];
    let mut spawn_of: HashMap<(i32, u64), usize> = HashMap::new();
    for r in &rounds {
        let Some(f) = r.freeze_end_tick else { continue };
        for ((t, id), st) in states.iter().filter(|((t, _), _)| *t == f - 1) {
            let _ = t;
            let (Some(side), Some(x), Some(y), Some(z)) = (side_of(st.side), st.x, st.y, st.z) else { continue };
            let p = [x, y, z];
            let idx = match spawns.iter().position(|s| s.side == side && dist3([s.x, s.y, s.z], p) < 16.0) {
                Some(i) => {
                    spawns[i].sightings += 1;
                    i
                }
                None => {
                    spawns.push(SpawnPoint { side: side.into(), x, y, z, sightings: 1 });
                    spawns.len() - 1
                }
            };
            spawn_of.insert((r.number, *id), idx);
        }
    }

    let places = PlaceIndex::build(place_samples(&parser)?);

    // Assemble throws.
    let mut used: HashSet<usize> = HashSet::new();
    let mut throws = vec![];
    let mut bot_throws = 0;
    for s in &shots {
        let Some(grenade) = grenade_of_weapon(&s.weapon) else { continue };
        let (Some(x), Some(y), Some(z), Some(pitch), Some(yaw)) = (s.x, s.y, s.z, s.pitch, s.yaw) else { continue };
        let Some(side) = side_of(s.side.as_deref()) else { continue };
        let Some(round) = round_of(s.tick) else { continue }; // warmup / between rounds
        if round.freeze_end_tick.is_some_and(|f| s.tick < f) {
            continue; // cannot throw during freeze time; ignore odd events
        }
        let release = [x, y, z];
        // Bots (Steam id 0) stand in for disconnected players: not pro data.
        let Some(sid) = s.steamid.filter(|v| *v != 0) else {
            bot_throws += 1;
            continue;
        };
        let sid = Some(sid);

        // Matching trajectory: same thrower and grenade, appearing just after release.
        let traj_idx = trajs
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                !used.contains(i)
                    && t.steamid == sid
                    && projectile_matches(grenade, &t.kind)
                    && t.start_tick >= s.tick
                    && t.start_tick <= s.tick + 32
            })
            .min_by_key(|(_, t)| t.start_tick - s.tick)
            .map(|(i, _)| i);
        if let Some(i) = traj_idx {
            used.insert(i);
        }
        let traj = traj_idx.map(|i| &trajs[i]);

        // Landing and detonation.
        let (land, detonate_tick) = match (grenade, traj) {
            (_, None) => (None, None),
            ("smoke", Some(t)) => match smokes.iter().find(|m| (m.entity_id, m.entity_serial) == t.entity) {
                Some(m) => (Some([m.x, m.y, m.z]), Some(m.start_tick)),
                None => (Some(t.last.1), None),
            },
            ("molotov" | "incendiary", Some(t)) => {
                match fires.iter().filter(|f| f.thrower_steamid == sid && f.start_tick >= t.start_tick && f.start_tick <= t.last.0 + 64).min_by_key(|f| f.start_tick) {
                    Some(f) => (Some([f.x, f.y, f.z]), Some(f.start_tick)),
                    None => (Some(t.last.1), Some(t.last.0)),
                }
            }
            (_, Some(t)) => (Some(t.last.1), Some(t.last.0)),
        };

        // Movement state at release and jump start.
        let at = sid.and_then(|id| states.get(&(s.tick, id)));
        let airborne = at.is_some_and(|a| a.is_jumping);
        let crouched = at.is_some_and(|a| a.is_crouched);
        let walking = at.is_some_and(|a| a.is_walking);
        let vel = at.map(|a| [a.velocity_x.unwrap_or(0.0), a.velocity_y.unwrap_or(0.0), a.velocity_z.unwrap_or(0.0)]).unwrap_or([0.0; 3]);
        let speed = (vel[0].powi(2) + vel[1].powi(2)).sqrt();
        let mut stand = release;
        if airborne {
            if let Some(id) = sid {
                let mut t = s.tick - 1;
                while t >= s.tick - PRE_WINDOW {
                    if let Some(st) = states.get(&(t, id)) {
                        if !st.is_jumping {
                            if let (Some(x), Some(y), Some(z)) = (st.x, st.y, st.z) {
                                stand = [x, y, z];
                            }
                            break;
                        }
                    }
                    t -= 1;
                }
            }
        }

        // Launch speed relative to the player -> throw strength.
        let launch_speed = traj.and_then(|t| {
            let (t2, p2) = t.second?;
            let dt = (t2 - t.first.0) as f32 / tick_rate;
            if dt <= 0.0 || dt > 4.0 / tick_rate {
                return None;
            }
            let v = [(p2[0] - t.first.1[0]) / dt, (p2[1] - t.first.1[1]) / dt, (p2[2] - t.first.1[2]) / dt];
            let rel = [v[0] - 1.25 * vel[0], v[1] - 1.25 * vel[1], v[2] - 1.25 * vel[2]];
            Some((rel[0].powi(2) + rel[1].powi(2) + rel[2].powi(2)).sqrt())
        });
        let throw_strength = launch_speed
            .filter(|_| speed < 30.0 && !airborne)
            .and_then(classify_strength)
            .map(str::to_string);
        let technique = technique(airborne, crouched, walking, speed, throw_strength.as_deref()).map(str::to_string);

        // Landing area. A smoke resting on top of something (door frame,
        // ledge) takes the name of the floor below it, not of a far-away
        // sample at the same height.
        let floor = land.and_then(|l| places.floor_below(l, 96.0));
        let land_elevation = match (land, &floor) {
            (Some(l), Some((_, fz))) => Some((l[2] - fz).max(0.0)),
            _ => None,
        };
        let land_place = match (&floor, land_elevation) {
            (Some((name, _)), Some(e)) if e >= ELEVATED_MIN && grenade != "flash" && grenade != "he" => Some(name.clone()),
            _ => land.and_then(|l| places.lookup(l, 320.0)),
        };
        let trajectory: Vec<[i32; 3]> = traj
            .map(|t| {
                let mut pts = t.points.clone();
                pts.sort_by_key(|(tick, _)| *tick);
                let n = pts.len();
                pts.iter()
                    .enumerate()
                    .filter(|(i, (tick, _))| *i == 0 || *i + 1 == n || (tick - t.first.0) % 8 == 0)
                    .map(|(_, (_, p))| [p[0].round() as i32, p[1].round() as i32, p[2].round() as i32])
                    .collect()
            })
            .unwrap_or_default();

        let team = sid.and_then(|id| clan.get(&id).cloned());
        let opponent = team.as_ref().and_then(|t| teams.iter().find(|o| *o != t).cloned());
        let spawn_index = sid.and_then(|id| spawn_of.get(&(round.number, id)).copied());
        let spawn_distance = spawn_index.map(|i| {
            let sp = &spawns[i];
            dist3([sp.x, sp.y, sp.z], stand)
        });

        throws.push(Throw {
            round: round.number,
            tick: s.tick,
            secs_after_freeze_end: round.freeze_end_tick.map(|f| (s.tick - f) as f32 / tick_rate),
            player: s.name.clone().unwrap_or_else(|| "unknown".into()),
            steam_id: sid,
            team,
            opponent,
            side: side.into(),
            grenade: grenade.into(),
            release,
            stand,
            pitch,
            yaw: normalize_yaw(yaw),
            airborne,
            crouched,
            walking,
            speed,
            launch_speed,
            throw_strength,
            technique,
            land,
            detonate_tick,
            throw_place: places.lookup(stand, 160.0),
            land_place,
            land_elevation,
            trajectory,
            spawn_index,
            spawn_distance,
        });
    }
    if bot_throws > 0 {
        warnings.push(format!("{bot_throws} throw(s) by bots (standing in for a disconnected player) were skipped"));
    }
    let unmatched = throws.iter().filter(|t| t.land.is_none()).count();
    if unmatched > 0 {
        warnings.push(format!("{unmatched} throw(s) had no recorded trajectory, so no landing position"));
    }

    Ok(DemoAnalysis {
        file_name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        sha256,
        map_name,
        server_name: header.server_name.clone(),
        build_num: header.build_num,
        patch_version: header.patch_version,
        tick_rate,
        playback_ticks: info.and_then(|i| i.playback_ticks),
        teams,
        rounds,
        spawns,
        throws,
        warnings,
        outline: places.outline(),
    })
}

pub fn normalize_yaw(y: f32) -> f32 {
    let mut y = y % 360.0;
    if y > 180.0 {
        y -= 360.0;
    } else if y <= -180.0 {
        y += 360.0;
    }
    y
}

/// Throw strength when the launch speed is within 8% of one of the three.
pub fn classify_strength(launch_speed: f32) -> Option<&'static str> {
    STRENGTHS
        .iter()
        .find(|(_, v)| (launch_speed - v).abs() <= v * 0.08)
        .map(|(n, _)| *n)
}

/// Technique from movement at release. Walk speed with a grenade out is about
/// 130 u/s, so 150+ means running.
pub fn technique(airborne: bool, crouched: bool, walking: bool, speed: f32, strength: Option<&str>) -> Option<&'static str> {
    let moving = speed >= 60.0;
    let running = speed >= 150.0 && !walking;
    Some(match (airborne, crouched) {
        (true, true) => "crouch_jump_throw",
        (true, false) if running => "run_jump_throw",
        (true, false) if moving => "walk_jump_throw",
        (true, false) => "jump_throw",
        (false, true) if !moving => "crouch_throw",
        (false, _) if running => "run_throw",
        (false, _) if moving => "walk_throw",
        (false, _) => return strength.map(|s| match s {
            "left_click" => "left_click",
            "right_click" => "right_click",
            _ => "left_right_click",
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strength_classification() {
        assert_eq!(classify_strength(676.0), Some("left_click"));
        assert_eq!(classify_strength(440.0), Some("left_right_click"));
        assert_eq!(classify_strength(192.0), Some("right_click"));
        assert_eq!(classify_strength(560.0), None);
    }

    #[test]
    fn technique_from_movement() {
        assert_eq!(technique(true, false, false, 2.0, None), Some("jump_throw"));
        assert_eq!(technique(true, false, false, 240.0, None), Some("run_jump_throw"));
        assert_eq!(technique(false, false, false, 230.0, None), Some("run_throw"));
        assert_eq!(technique(false, false, true, 120.0, None), Some("walk_throw"));
        assert_eq!(technique(false, true, false, 0.0, Some("left_click")), Some("crouch_throw"));
        assert_eq!(technique(false, false, false, 0.0, Some("right_click")), Some("right_click"));
        assert_eq!(technique(false, false, false, 0.0, None), None);
    }

    #[test]
    fn yaw_is_normalized() {
        assert_eq!(normalize_yaw(190.0), -170.0);
        assert_eq!(normalize_yaw(-190.0), 170.0);
        assert_eq!(normalize_yaw(45.0), 45.0);
    }

    #[test]
    fn place_index_prefers_same_height() {
        let idx = PlaceIndex::build(vec![([0.0, 0.0, 0.0], "Street".into()), ([40.0, 0.0, 200.0], "Roof".into())]);
        assert_eq!(idx.lookup([30.0, 0.0, 190.0], 300.0).as_deref(), Some("Roof"));
        assert_eq!(idx.lookup([5.0, 0.0, 0.0], 300.0).as_deref(), Some("Street"));
        assert_eq!(idx.lookup([5000.0, 0.0, 0.0], 300.0), None);
    }
}
