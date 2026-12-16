//! CS2 Game State Integration (Valve's documented HTTP push API).
//!
//! Only the `provider`, `map`, `round` and `player_id` components are
//! requested. SmokeLab never asks for or reads player position, and it does
//! not touch game memory or files other than writing its own GSI .cfg.
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Deserialize)]
pub struct Payload {
    pub provider: Option<Provider>,
    pub map: Option<MapState>,
    pub round: Option<RoundState>,
    pub player: Option<PlayerState>,
    pub auth: Option<Auth>,
}

#[derive(Debug, Default, Deserialize)]
pub struct Provider {
    pub steamid: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct MapState {
    pub name: Option<String>,
    pub phase: Option<String>, // warmup, live, intermission, gameover
    pub round: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
pub struct RoundState {
    pub phase: Option<String>, // freezetime, live, over
}

#[derive(Debug, Default, Deserialize)]
pub struct PlayerState {
    pub steamid: Option<String>,
    pub team: Option<String>, // "T" | "CT"
}

#[derive(Debug, Default, Deserialize)]
pub struct Auth {
    pub token: Option<String>,
}

/// What the frontend sees.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GsiStatus {
    pub connected: bool,
    pub map_name: Option<String>,
    pub map_id: Option<String>,
    pub map_phase: Option<String>,
    pub round_phase: Option<String>,
    pub round: Option<i64>,
    pub team: Option<String>,
    pub last_message_at: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutoRules {
    pub show_t: bool,
    pub show_ct: bool,
    pub hide_on_live: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    None,
    /// Freeze time started: show the grid for this map/side.
    ShowGrid { map_name: String, side: String },
    /// Freeze time ended: hide if SmokeLab showed itself.
    Hide,
}

/// Tracks round phase transitions and decides when to show/hide.
#[derive(Debug, Default)]
pub struct Tracker {
    pub round_phase: Option<String>,
    pub team: Option<String>,
    pub map_name: Option<String>,
    pub auto_shown: bool,
}

impl Tracker {
    pub fn update(&mut self, p: &Payload, rules: AutoRules) -> Action {
        let new_phase = p.round.as_ref().and_then(|r| r.phase.clone());
        let map_name = p.map.as_ref().and_then(|m| m.name.clone());
        let map_phase = p.map.as_ref().and_then(|m| m.phase.clone());
        // Only trust `player.team` when the player block is the local player
        // (while dead, CS2 reports the spectated player).
        let local = match (&p.provider, &p.player) {
            (Some(pr), Some(pl)) => pr.steamid.is_some() && pr.steamid == pl.steamid,
            _ => false,
        };
        if local {
            if let Some(t) = p.player.as_ref().and_then(|pl| pl.team.clone()) {
                self.team = Some(t);
            }
        }
        if map_name.is_some() {
            self.map_name = map_name.clone();
        } else if p.map.is_none() {
            // Left the match / main menu.
            self.map_name = None;
            self.round_phase = None;
            return self.hide_if_auto(rules);
        }

        let prev = std::mem::replace(&mut self.round_phase, new_phase.clone());
        if prev == new_phase {
            return Action::None;
        }
        let in_warmup = map_phase.as_deref() == Some("warmup");
        match new_phase.as_deref() {
            Some("freezetime") if !in_warmup => {
                let side = self.team.clone().unwrap_or_default();
                let wanted = (side == "T" && rules.show_t) || (side == "CT" && rules.show_ct);
                match (&self.map_name, wanted) {
                    (Some(m), true) => {
                        self.auto_shown = true;
                        Action::ShowGrid { map_name: m.clone(), side }
                    }
                    _ => Action::None,
                }
            }
            Some("live") | Some("over") if prev.as_deref() == Some("freezetime") => self.hide_if_auto(rules),
            _ => Action::None,
        }
    }

    fn hide_if_auto(&mut self, rules: AutoRules) -> Action {
        if self.auto_shown && rules.hide_on_live {
            self.auto_shown = false;
            Action::Hide
        } else {
            Action::None
        }
    }

    /// The user toggled the window themselves: never auto-hide it.
    pub fn user_took_over(&mut self) {
        self.auto_shown = false;
    }
}

pub fn token_ok(p: &Payload, expected: &str) -> bool {
    !expected.is_empty() && p.auth.as_ref().and_then(|a| a.token.as_deref()) == Some(expected)
}

/// Contents of `gamestate_integration_smokelab.cfg`.
pub fn cfg_contents(port: u16, token: &str) -> String {
    format!(
        r#""SmokeLab CS2"
{{
    "uri"       "http://127.0.0.1:{port}/"
    "timeout"   "1.0"
    "buffer"    "0.0"
    "throttle"  "0.1"
    "heartbeat" "10.0"
    "auth"
    {{
        "token" "{token}"
    }}
    "data"
    {{
        "provider"  "1"
        "map"       "1"
        "round"     "1"
        "player_id" "1"
    }}
}}
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: AutoRules = AutoRules { show_t: true, show_ct: false, hide_on_live: true };

    fn payload(phase: &str, team: &str, map_phase: &str) -> Payload {
        serde_json::from_str(&format!(
            r#"{{"provider":{{"steamid":"1"}},"map":{{"name":"de_ancient","phase":"{map_phase}","round":3}},
                "round":{{"phase":"{phase}"}},"player":{{"steamid":"1","team":"{team}"}},"auth":{{"token":"abc"}}}}"#
        ))
        .unwrap()
    }

    #[test]
    fn t_freezetime_shows_then_live_hides() {
        let mut t = Tracker::default();
        assert_eq!(t.update(&payload("over", "T", "live"), RULES), Action::None);
        assert_eq!(
            t.update(&payload("freezetime", "T", "live"), RULES),
            Action::ShowGrid { map_name: "de_ancient".into(), side: "T".into() }
        );
        // Repeated heartbeats in the same phase do nothing.
        assert_eq!(t.update(&payload("freezetime", "T", "live"), RULES), Action::None);
        assert_eq!(t.update(&payload("live", "T", "live"), RULES), Action::Hide);
    }

    #[test]
    fn ct_side_and_warmup_are_ignored_by_default() {
        let mut t = Tracker::default();
        assert_eq!(t.update(&payload("freezetime", "CT", "live"), RULES), Action::None);
        assert_eq!(t.update(&payload("live", "CT", "live"), RULES), Action::None);
        let mut t = Tracker::default();
        assert_eq!(t.update(&payload("freezetime", "T", "warmup"), RULES), Action::None);
    }

    #[test]
    fn manual_toggle_prevents_auto_hide() {
        let mut t = Tracker::default();
        t.update(&payload("freezetime", "T", "live"), RULES);
        t.user_took_over();
        assert_eq!(t.update(&payload("live", "T", "live"), RULES), Action::None);
    }

    #[test]
    fn spectated_player_team_is_not_trusted() {
        let mut t = Tracker::default();
        let p: Payload = serde_json::from_str(
            r#"{"provider":{"steamid":"1"},"map":{"name":"de_nuke","phase":"live"},
                "round":{"phase":"freezetime"},"player":{"steamid":"2","team":"T"}}"#,
        )
        .unwrap();
        assert_eq!(t.update(&p, RULES), Action::None);
        assert_eq!(t.team, None);
    }

    #[test]
    fn auth_and_cfg() {
        let p = payload("live", "T", "live");
        assert!(token_ok(&p, "abc"));
        assert!(!token_ok(&p, "nope"));
        assert!(!token_ok(&p, ""));
        let cfg = cfg_contents(3017, "abc");
        assert!(cfg.contains("http://127.0.0.1:3017/"));
        assert!(cfg.contains("\"token\" \"abc\""));
        assert!(!cfg.contains("position"), "never request player position");
    }
}
