//! SmokeLab CS2 - desktop backend.
//!
//! Game independence: SmokeLab only reads Valve's documented Game State
//! Integration (map, team, round phase). No memory access, no injection, no
//! hooks, no screen capture of the game, no position tracking, no automation.

mod commands;
pub mod cs2;
pub mod db;
pub mod demo;
pub mod error;
pub mod gsi;
mod gsi_server;
mod hotkeys;
pub mod models;
pub mod settings;
pub mod srs;
pub mod starter;
mod state;
mod window;

use state::AppState;
use std::sync::{Arc, Mutex, RwLock};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // A second launch just brings the existing window forward.
            if let Some(w) = app.get_webview_window(window::MAIN) {
                let _ = w.show();
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(hotkeys::on_shortcut)
                .build(),
        )
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let database = db::Db::open(&data_dir.join("smokelab.sqlite"), data_dir.join("media"))
                .map_err(|e| Box::<dyn std::error::Error>::from(e.to_string()))?;
            // First launch: load the built-in parsed pro demos (a few hundred ms).
            if let Err(e) = database.import_starter_once() {
                log::warn!("starter data not loaded: {e}");
            }
            let settings = settings::Settings::load(&database)
                .map_err(|e| Box::<dyn std::error::Error>::from(e.to_string()))?;
            if let Some(w) = app.get_webview_window(window::MAIN) {
                let _ = w.set_always_on_top(settings.always_on_top);
            }
            app.manage(AppState {
                db: Arc::new(database),
                settings: RwLock::new(settings),
                gsi: Mutex::new(Default::default()),
                hotkeys: Mutex::new(vec![]),
                hotkey_errors: Mutex::new(vec![]),
            });
            let handle = app.handle().clone();
            gsi_server::restart(&handle);
            hotkeys::apply(&handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_maps,
            commands::list_spawns,
            commands::upsert_spawn,
            commands::delete_spawn,
            commands::list_destinations,
            commands::upsert_destination,
            commands::delete_destination,
            commands::set_preferred_destination,
            commands::register_map_version,
            commands::list_lineups,
            commands::get_lineup,
            commands::upsert_lineup,
            commands::delete_lineup,
            commands::set_lineup_status,
            commands::set_favorite,
            commands::set_note,
            commands::add_media,
            commands::remove_media,
            commands::set_media_crop,
            commands::instant_grid,
            commands::list_observations,
            commands::import_demos,
            commands::find_demo_files,
            commands::list_demo_imports,
            commands::set_demo_meta,
            commands::delete_demo_import,
            commands::import_starter_pack,
            commands::map_outline,
            commands::promote_observation,
            commands::record_attempt,
            commands::set_level,
            commands::training_overview,
            commands::exam_pick,
            commands::dashboard_stats,
            commands::coverage,
            commands::coverage_markdown,
            commands::save_text_file,
            commands::import_pack,
            commands::export_pack,
            commands::update_history,
            commands::check_for_updates,
            commands::get_settings,
            commands::save_settings,
            commands::gsi_info,
            commands::gsi_cfg_preview,
            commands::install_gsi_cfg,
            commands::hide_window,
            commands::app_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running SmokeLab CS2");
}
