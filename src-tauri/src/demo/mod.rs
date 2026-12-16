//! Offline pro demo analysis (phase 2).
//!
//! `extract` reads a recorded `.dem` file. This module holds the rules that
//! turn raw throws into candidate lineups: when two throws are the same
//! lineup, when a throw counts as an instant spawn throw, and how candidates
//! are named. The database side lives in `db::demos`.

pub mod extract;

pub use extract::{analyze, DemoAnalysis, Throw};

/// Same throw spot: within this many units on the ground plane...
pub const SAME_SPOT_XY: f32 = 24.0;
/// ...and this many units in height (jump throws, stairs).
pub const SAME_SPOT_Z: f32 = 40.0;
/// Same aim: pitch and yaw each within this many degrees.
pub const SAME_AIM_DEG: f32 = 1.5;
/// Same landing: within this many units (when both landings are known).
pub const SAME_LANDING: f32 = 150.0;

/// An instant spawn throw is released from the spawn spot itself...
pub const INSTANT_MAX_SPAWN_DISTANCE: f32 = 32.0;
/// ...within this many seconds of freeze time ending.
pub const INSTANT_MAX_SECS: f32 = 6.0;

/// The geometry that identifies a lineup.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geometry {
    pub stand: [f32; 3],
    pub pitch: f32,
    pub yaw: f32,
    pub land: Option<[f32; 3]>,
}

impl From<&Throw> for Geometry {
    fn from(t: &Throw) -> Self {
        Geometry { stand: t.stand, pitch: t.pitch, yaw: t.yaw, land: t.land }
    }
}

pub fn angle_diff(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(360.0);
    d.min(360.0 - d)
}

/// Two throws (of the same map, side and grenade) are the same lineup when
/// they are thrown from the same spot with the same aim and land in the same
/// place.
pub fn same_lineup(a: &Geometry, b: &Geometry) -> bool {
    let dxy = ((a.stand[0] - b.stand[0]).powi(2) + (a.stand[1] - b.stand[1]).powi(2)).sqrt();
    let dz = (a.stand[2] - b.stand[2]).abs();
    let land_ok = match (a.land, b.land) {
        (Some(x), Some(y)) => extract::dist3(x, y) <= SAME_LANDING,
        _ => true,
    };
    dxy <= SAME_SPOT_XY
        && dz <= SAME_SPOT_Z
        && (a.pitch - b.pitch).abs() <= SAME_AIM_DEG
        && angle_diff(a.yaw, b.yaw) <= SAME_AIM_DEG
        && land_ok
}

/// A smoke that settles on top of a door frame or ledge and spills down.
pub fn is_elevated_smoke(t: &Throw) -> bool {
    t.grenade == "smoke" && t.land_elevation.is_some_and(|e| e >= extract::ELEVATED_MIN)
}

pub fn is_instant(t: &Throw) -> bool {
    t.spawn_distance.is_some_and(|d| d <= INSTANT_MAX_SPAWN_DISTANCE)
        && t.secs_after_freeze_end.is_some_and(|s| (0.0..=INSTANT_MAX_SECS).contains(&s))
}

/// A throw becomes a candidate lineup on its own when it is an instant spawn
/// throw or was thrown from a standstill (standing or a standing jump throw).
/// Moving throws need a second matching throw first.
pub fn is_lineup_worthy(t: &Throw) -> bool {
    is_instant(t) || t.speed < STANDSTILL_SPEED
}

/// Below this horizontal speed (u/s) a player counts as standing still.
pub const STANDSTILL_SPEED: f32 = 60.0;

/// "TopofMid" -> "Top of Mid", "CTSpawn" -> "CT Spawn", "BombsiteA" -> "Bombsite A".
/// Valve nav place names, only spaced out for reading.
pub fn pretty_place(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if i > 0 && c.is_uppercase() {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
            if prev.is_lowercase() || prev.is_ascii_digit() || (prev.is_uppercase() && next_lower) {
                out.push(' ');
            }
        } else if i > 0 && c.is_ascii_digit() && chars[i - 1].is_alphabetic() {
            out.push(' ');
        }
        out.push(c);
    }
    // "Topof Mid" -> "Top of Mid"
    let words: Vec<String> = out
        .split(' ')
        .flat_map(|w| {
            if w.len() > 3 && w.ends_with("of") && w.chars().next().is_some_and(char::is_uppercase) {
                vec![w[..w.len() - 2].to_string(), "of".to_string()]
            } else {
                vec![w.to_string()]
            }
        })
        .collect();
    words.join(" ")
}

pub fn grenade_label(g: &str) -> &'static str {
    match g {
        "smoke" => "Smoke",
        "flash" => "Flash",
        "molotov" => "Molotov",
        "incendiary" => "Incendiary",
        "he" => "HE",
        "decoy" => "Decoy",
        _ => "Grenade",
    }
}

/// Title for a lineup created from a demo throw. Only uses facts from the demo.
pub fn candidate_title(t: &Throw, spawn_number: Option<i64>) -> String {
    let mut to = t.land_place.as_deref().map(pretty_place).unwrap_or_else(|| "unknown area".into());
    if is_elevated_smoke(t) {
        to.push_str(" (elevated)");
    }
    let from = match (spawn_number, is_instant(t)) {
        (Some(n), true) => format!("{} spawn {n}", t.side),
        _ => t.throw_place.as_deref().map(pretty_place).unwrap_or_else(|| "unknown spot".into()),
    };
    format!("{} to {to} from {from}", grenade_label(&t.grenade))
}

/// Short factual description of how the pro threw it.
pub fn movement_note(t: &Throw) -> String {
    let mut parts = vec![];
    if t.airborne {
        parts.push(if t.speed < 60.0 { "Jump throw from a standstill".to_string() } else { format!("Jump throw while moving ({:.0} u/s)", t.speed) });
        parts.push("setpos puts you on the take-off spot".to_string());
    } else if t.speed >= 60.0 {
        parts.push(format!("Thrown while moving ({:.0} u/s at release)", t.speed));
        parts.push("setpos is the release point".to_string());
    } else {
        parts.push("Thrown standing still".to_string());
    }
    if t.crouched {
        parts.push("crouched".to_string());
    }
    format!("{} (from the pro demo).", parts.join(", "))
}

/// Measured landing facts worth knowing about the smoke.
pub fn quality_note(t: &Throw) -> Option<String> {
    let e = t.land_elevation?;
    if is_elevated_smoke(t) {
        Some(format!(
            "Settles {e:.0} units above the floor below it (on top of a ledge or door frame), so the smoke spills down over the opening: a waterfall-style smoke. Measured from the pro demo."
        ))
    } else if t.grenade == "smoke" && e < 16.0 {
        Some("Lands on the ground (measured from the pro demo).".into())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn throw(stand: [f32; 3], pitch: f32, yaw: f32, land: Option<[f32; 3]>) -> Throw {
        Throw {
            round: 1,
            tick: 100,
            secs_after_freeze_end: Some(0.3),
            player: "p".into(),
            steam_id: Some(1),
            team: None,
            opponent: None,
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
            land,
            detonate_tick: None,
            throw_place: Some("TSpawn".into()),
            land_place: Some("SnipersNest".into()),
            land_elevation: Some(0.0),
            trajectory: vec![],
            spawn_index: Some(0),
            spawn_distance: Some(0.0),
        }
    }

    #[test]
    fn same_lineup_tolerances() {
        // Two real Mirage window smokes from the same T spawn (B8 vs Vitality).
        let a = throw([1216.0, -16.0, -164.0], -43.50, -166.53, Some([-1197.0, -625.0, -166.0]));
        let b = throw([1216.0, -16.0, -164.0], -44.07, -166.34, Some([-1206.0, -631.0, -166.0]));
        assert!(same_lineup(&(&a).into(), &(&b).into()));
        // Same spot, different aim -> different lineup.
        let c = throw([1216.0, -16.0, -164.0], -58.41, -163.94, Some([-74.0, -389.0, -166.0]));
        assert!(!same_lineup(&(&a).into(), &(&c).into()));
        // Same aim, other spawn -> different lineup.
        let d = throw([1296.0, 32.0, -168.0], -43.50, -166.53, None);
        assert!(!same_lineup(&(&a).into(), &(&d).into()));
        // Yaw wraps around 180.
        let e = throw([0.0, 0.0, 0.0], -10.0, 179.6, None);
        let f = throw([0.0, 0.0, 0.0], -10.0, -179.6, None);
        assert!(same_lineup(&(&e).into(), &(&f).into()));
    }

    #[test]
    fn instant_rule() {
        let mut t = throw([0.0; 3], 0.0, 0.0, None);
        assert!(is_instant(&t));
        t.spawn_distance = Some(214.0); // walked to a spot first
        assert!(!is_instant(&t));
        t.spawn_distance = Some(0.0);
        t.secs_after_freeze_end = Some(11.0);
        assert!(!is_instant(&t));
    }

    #[test]
    fn place_names() {
        assert_eq!(pretty_place("TopofMid"), "Top of Mid");
        assert_eq!(pretty_place("CTSpawn"), "CT Spawn");
        assert_eq!(pretty_place("TRamp"), "T Ramp");
        assert_eq!(pretty_place("BombsiteA"), "Bombsite A");
        assert_eq!(pretty_place("SnipersNest"), "Snipers Nest");
        assert_eq!(pretty_place("Apartments"), "Apartments");
    }

    #[test]
    fn elevated_smokes_are_named_and_noted() {
        // Real Dust II numbers: door-frame smoke at z 50, floor at z -70.
        let mut t = throw([0.0; 3], 0.0, 0.0, None);
        t.land_place = Some("MidDoors".into());
        t.spawn_distance = Some(500.0);
        t.throw_place = Some("OutsideLong".into());
        t.land_elevation = Some(120.0);
        assert_eq!(candidate_title(&t, None), "Smoke to Mid Doors (elevated) from Outside Long");
        assert!(quality_note(&t).unwrap().contains("waterfall"));
        t.land_elevation = Some(1.0);
        assert_eq!(candidate_title(&t, None), "Smoke to Mid Doors from Outside Long");
    }

    #[test]
    fn titles() {
        let t = throw([0.0; 3], 0.0, 0.0, None);
        assert_eq!(candidate_title(&t, Some(3)), "Smoke to Snipers Nest from T spawn 3");
        let mut u = t.clone();
        u.spawn_distance = Some(300.0);
        assert_eq!(candidate_title(&u, Some(3)), "Smoke to Snipers Nest from T Spawn");
    }
}
