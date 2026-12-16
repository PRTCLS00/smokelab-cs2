use crate::db::Db;
use crate::gsi::{GsiStatus, Tracker};
use crate::settings::Settings;
use std::sync::{Arc, Mutex, RwLock};
use tauri_plugin_global_shortcut::Shortcut;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HotAction {
    Toggle,
    Instant,
}

#[derive(Default)]
pub struct GsiRuntime {
    pub status: GsiStatus,
    pub tracker: Tracker,
    pub server: Option<Arc<tiny_http::Server>>,
    pub port: u16,
    pub error: Option<String>,
}

pub struct AppState {
    pub db: Arc<Db>,
    pub settings: RwLock<Settings>,
    pub gsi: Mutex<GsiRuntime>,
    pub hotkeys: Mutex<Vec<(Shortcut, HotAction)>>,
    pub hotkey_errors: Mutex<Vec<String>>,
}

impl AppState {
    pub fn settings(&self) -> Settings {
        self.settings.read().unwrap_or_else(|e| e.into_inner()).clone()
    }
}
