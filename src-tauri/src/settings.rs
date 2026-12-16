//! Typed application settings, persisted as one JSON value in SQLite.
use crate::db::Db;
use crate::error::AppResult;
use serde::{Deserialize, Serialize};

pub const SETTINGS_KEY: &str = "app_settings";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Listen for CS2 Game State Integration (map, team, round phase only).
    pub gsi_enabled: bool,
    pub gsi_port: u16,
    pub gsi_token: String,
    /// Show the instant smoke grid when a T-side freeze time starts.
    pub auto_show_t: bool,
    /// Also show it on CT-side freeze time.
    pub auto_show_ct: bool,
    /// Hide again when freeze time ends (only if SmokeLab showed itself).
    pub auto_hide_on_live: bool,
    pub always_on_top: bool,
    pub hotkey_toggle: String,
    pub hotkey_instant: String,
    pub learning_mode: String,
    pub hide_mastered: bool,
    pub cs2_cfg_dir: Option<String>,
    pub last_map: Option<String>,
    pub last_side: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            gsi_enabled: true,
            gsi_port: 3017,
            gsi_token: String::new(),
            auto_show_t: true,
            auto_show_ct: false,
            auto_hide_on_live: true,
            always_on_top: false,
            hotkey_toggle: "Ctrl+Alt+S".into(),
            hotkey_instant: "Ctrl+Alt+G".into(),
            learning_mode: "reference".into(),
            hide_mastered: false,
            cs2_cfg_dir: None,
            last_map: None,
            last_side: "T".into(),
        }
    }
}

impl Settings {
    pub fn load(db: &Db) -> AppResult<Settings> {
        let mut s: Settings = match db.get_setting_raw(SETTINGS_KEY)? {
            Some(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            None => Settings::default(),
        };
        if s.gsi_token.is_empty() {
            s.gsi_token = uuid::Uuid::new_v4().simple().to_string();
            s.save(db)?;
        }
        Ok(s)
    }

    pub fn save(&self, db: &Db) -> AppResult<()> {
        db.set_setting_raw(SETTINGS_KEY, &serde_json::to_string(self)?)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.gsi_port < 1024 {
            return Err("GSI port must be 1024 or higher".into());
        }
        if !["reference", "memory", "exam"].contains(&self.learning_mode.as_str()) {
            return Err("invalid learning mode".into());
        }
        if !["T", "CT"].contains(&self.last_side.as_str()) {
            return Err("invalid side".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_generate_token_and_persist() {
        let (db, _d) = crate::db::test_db();
        let s = Settings::load(&db).unwrap();
        assert_eq!(s.gsi_token.len(), 32);
        let again = Settings::load(&db).unwrap();
        assert_eq!(s, again);
    }

    #[test]
    fn unknown_fields_fall_back_to_defaults() {
        let (db, _d) = crate::db::test_db();
        db.set_setting_raw(SETTINGS_KEY, r#"{"gsiPort": 4000, "futureField": true}"#).unwrap();
        let s = Settings::load(&db).unwrap();
        assert_eq!(s.gsi_port, 4000);
        assert!(s.auto_show_t);
    }
}
