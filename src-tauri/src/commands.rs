//! Tauri commands exposed to the React frontend.
use crate::db::Db;
use crate::error::{AppError, AppResult};
use crate::gsi::{self, GsiStatus};
use crate::models::*;
use crate::settings::Settings;
use crate::state::AppState;
use crate::{cs2, gsi_server, hotkeys, window};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State};

type S<'a> = State<'a, AppState>;

fn db<'a>(s: &'a S) -> &'a Db {
    &s.db
}

// ------------------------------------------------------------------ catalog
#[tauri::command]
pub fn list_maps(s: S) -> AppResult<Vec<MapInfo>> {
    db(&s).list_maps()
}
#[tauri::command]
pub fn list_spawns(s: S, map_id: String, side: Option<String>) -> AppResult<Vec<Spawn>> {
    db(&s).list_spawns(&map_id, side.as_deref())
}
#[tauri::command]
pub fn upsert_spawn(s: S, input: SpawnInput) -> AppResult<i64> {
    db(&s).upsert_spawn(&input, "user")
}
#[tauri::command]
pub fn delete_spawn(s: S, id: i64) -> AppResult<()> {
    db(&s).delete_spawn(id)
}
#[tauri::command]
pub fn list_destinations(s: S, map_id: String) -> AppResult<Vec<Destination>> {
    db(&s).list_destinations(&map_id)
}
#[tauri::command]
pub fn upsert_destination(s: S, input: DestinationInput) -> AppResult<i64> {
    db(&s).upsert_destination(&input)
}
#[tauri::command]
pub fn delete_destination(s: S, id: i64) -> AppResult<()> {
    db(&s).delete_destination(id)
}
#[tauri::command]
pub fn set_preferred_destination(s: S, map_id: String, destination_id: Option<i64>) -> AppResult<()> {
    db(&s).set_preferred_destination(&map_id, destination_id)
}
#[tauri::command]
pub fn register_map_version(s: S, map_id: String, label: String, notes: Option<String>) -> AppResult<i64> {
    db(&s).register_map_version(&map_id, &label, notes.as_deref())
}

// ------------------------------------------------------------------ lineups
#[tauri::command]
pub fn list_lineups(s: S, filter: LineupFilter) -> AppResult<Vec<LineupSummary>> {
    db(&s).list_lineups(&filter)
}
#[tauri::command]
pub fn get_lineup(s: S, id: i64) -> AppResult<LineupDetail> {
    db(&s).get_lineup(id)
}
#[tauri::command]
pub fn upsert_lineup(s: S, input: LineupInput) -> AppResult<i64> {
    db(&s).upsert_lineup(&input, "user", "recreated")
}
#[tauri::command]
pub fn delete_lineup(s: S, id: i64) -> AppResult<()> {
    db(&s).delete_lineup(id)
}
#[tauri::command]
pub fn set_lineup_status(s: S, id: i64, status: String) -> AppResult<()> {
    db(&s).set_lineup_status(id, &status)
}
#[tauri::command]
pub fn set_favorite(s: S, id: i64, favorite: bool) -> AppResult<()> {
    db(&s).set_favorite(id, favorite)
}
#[tauri::command]
pub fn set_note(s: S, id: i64, body: String) -> AppResult<()> {
    db(&s).set_note(id, &body)
}
#[tauri::command]
pub fn add_media(s: S, lineup_id: i64, kind: String, path: String) -> AppResult<i64> {
    db(&s).add_media(lineup_id, &kind, Path::new(&path), "user_import", None, None)
}
#[tauri::command]
pub fn remove_media(s: S, media_id: i64) -> AppResult<()> {
    db(&s).remove_media(media_id)
}
#[tauri::command]
pub fn set_media_crop(s: S, media_id: i64, crop: Option<String>) -> AppResult<()> {
    db(&s).set_media_crop(media_id, crop.as_deref())
}
#[tauri::command]
pub fn instant_grid(s: S, map_id: String, side: String) -> AppResult<InstantGrid> {
    {
        let mut st = s.settings.write().unwrap_or_else(|e| e.into_inner());
        if st.last_map.as_deref() != Some(&map_id) || st.last_side != side {
            st.last_map = Some(map_id.clone());
            st.last_side = side.clone();
            let _ = st.save(&s.db);
        }
    }
    db(&s).instant_grid(&map_id, &side)
}
#[tauri::command]
pub fn list_observations(s: S, map_id: Option<String>, unmatched_only: bool) -> AppResult<Vec<ProObservation>> {
    db(&s).list_observations(map_id.as_deref(), unmatched_only)
}

// ------------------------------------------------------------------ pro demos
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DemoProgress {
    index: usize,
    total: usize,
    file_name: String,
    stage: &'static str,
}

/// Parse and store demos one after another, off the UI thread. Each file
/// reports its own result; one bad file doesn't stop the batch.
#[tauri::command]
pub async fn import_demos(app: AppHandle, paths: Vec<String>, meta: DemoMeta) -> AppResult<Vec<DemoImportResult>> {
    let database = app.state::<AppState>().db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Emitter;
        let total = paths.len();
        let mut out = vec![];
        for (index, p) in paths.iter().enumerate() {
            let path = PathBuf::from(p);
            let file_name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.clone());
            let emit = |stage| {
                let _ = app.emit("demo-progress", DemoProgress { index, total, file_name: file_name.clone(), stage });
            };
            emit("reading");
            let r = (|| -> AppResult<DemoImportResult> {
                if !p.to_ascii_lowercase().ends_with(".dem") {
                    return Err(AppError::invalid("not a .dem file (extract .rar/.zip/.gz archives first)"));
                }
                let sha = crate::demo::extract::sha256_file(&path).map_err(|e| AppError::invalid(e.to_string()))?;
                if matches!(database.stored_import(&sha)?, Some((_, v, _)) if v >= crate::db::demos::PARSER_VERSION) {
                    return Ok(DemoImportResult { file_name: file_name.clone(), already_imported: true, ..Default::default() });
                }
                emit("parsing");
                let a = crate::demo::analyze(&path).map_err(|e| AppError::invalid(e.to_string()))?;
                emit("saving");
                database.import_demo(&a, &meta)
            })();
            out.push(r.unwrap_or_else(|e| DemoImportResult { file_name: file_name.clone(), error: Some(e.to_string()), ..Default::default() }));
        }
        let _ = app.emit("demo-progress", DemoProgress { index: total, total, file_name: String::new(), stage: "done" });
        out
    })
    .await
    .map_err(|e| AppError::invalid(format!("demo import stopped: {e}")))
}

/// Every .dem file in a folder (and up to 3 levels of subfolders).
#[tauri::command]
pub fn find_demo_files(dir: String) -> AppResult<Vec<String>> {
    fn walk(d: &Path, depth: u32, out: &mut Vec<String>) -> std::io::Result<()> {
        for e in std::fs::read_dir(d)? {
            let e = e?;
            let p = e.path();
            if p.is_dir() && depth < 3 {
                walk(&p, depth + 1, out)?;
            } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dem")) {
                out.push(p.to_string_lossy().into_owned());
            }
        }
        Ok(())
    }
    let mut out = vec![];
    walk(Path::new(&dir), 0, &mut out)?;
    out.sort();
    Ok(out)
}
#[tauri::command]
pub fn list_demo_imports(s: S) -> AppResult<Vec<DemoImport>> {
    db(&s).list_demo_imports()
}
#[tauri::command]
pub fn set_demo_meta(s: S, id: i64, meta: DemoMeta) -> AppResult<()> {
    db(&s).set_demo_meta(id, &meta)
}
#[tauri::command]
pub fn map_outline(s: S, map_id: String) -> AppResult<Vec<crate::demo::extract::MapCell>> {
    db(&s).map_outline(&map_id)
}
#[tauri::command]
pub fn promote_observation(s: S, id: i64) -> AppResult<i64> {
    db(&s).promote_observation(id)
}
#[tauri::command]
pub fn import_starter_pack(s: S) -> AppResult<Vec<DemoImportResult>> {
    db(&s).import_starter()
}
#[tauri::command]
pub fn delete_demo_import(s: S, id: i64) -> AppResult<i64> {
    db(&s).delete_demo_import(id)
}

// ------------------------------------------------------------------ learning
#[tauri::command]
pub fn record_attempt(s: S, lineup_id: i64, success: bool, mode: String) -> AppResult<Progress> {
    db(&s).record_attempt(lineup_id, success, &mode)
}
#[tauri::command]
pub fn set_level(s: S, lineup_id: i64, level: String) -> AppResult<()> {
    db(&s).set_level(lineup_id, &level)
}
#[tauri::command]
pub fn training_overview(s: S) -> AppResult<TrainingOverview> {
    db(&s).training_overview()
}
#[tauri::command]
pub fn exam_pick(s: S, map_id: Option<String>, exclude_id: Option<i64>) -> AppResult<Option<LineupSummary>> {
    db(&s).exam_pick(map_id.as_deref(), exclude_id)
}
#[tauri::command]
pub fn dashboard_stats(s: S) -> AppResult<DashboardStats> {
    db(&s).dashboard_stats()
}

// ------------------------------------------------------------------ coverage & updates
#[tauri::command]
pub fn coverage(s: S) -> AppResult<Vec<MapCoverage>> {
    db(&s).coverage()
}
#[tauri::command]
pub fn coverage_markdown(s: S) -> AppResult<String> {
    db(&s).coverage_markdown()
}
#[tauri::command]
pub fn save_text_file(path: String, contents: String) -> AppResult<()> {
    std::fs::write(path, contents)?;
    Ok(())
}
#[tauri::command]
pub fn import_pack(s: S, path: String) -> AppResult<ImportResult> {
    let p = PathBuf::from(&path);
    let file = if p.is_dir() { p.join(crate::db::packs::PACK_FILE) } else { p };
    db(&s).import_pack(&file)
}
#[tauri::command]
pub fn export_pack(s: S, dir: String, name: String, map_id: Option<String>, user_only: bool) -> AppResult<usize> {
    db(&s).export_pack(Path::new(&dir), &name, map_id.as_deref(), user_only)
}
#[tauri::command]
pub fn update_history(s: S) -> AppResult<Vec<UpdateEntry>> {
    db(&s).update_history(100)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheck {
    pub configured: bool,
    pub message: String,
}

/// No online lineup feed exists yet, so this reports that honestly instead
/// of pretending to check. Packs can be imported manually meanwhile.
#[tauri::command]
pub fn check_for_updates() -> UpdateCheck {
    UpdateCheck {
        configured: false,
        message: "No online update source is configured yet. Import a lineup pack from a folder instead. \
                  Online updates arrive in a later phase, once a real lineup feed exists."
            .into(),
    }
}

// ------------------------------------------------------------------ settings, GSI, window
#[tauri::command]
pub fn get_settings(s: S) -> Settings {
    s.settings()
}

#[tauri::command]
pub fn save_settings(app: AppHandle, s: S, settings: Settings) -> AppResult<Settings> {
    settings.validate().map_err(AppError::Invalid)?;
    let old = s.settings();
    settings.save(&s.db)?;
    *s.settings.write().unwrap_or_else(|e| e.into_inner()) = settings.clone();
    if old.gsi_enabled != settings.gsi_enabled || old.gsi_port != settings.gsi_port {
        gsi_server::restart(&app);
    }
    if old.hotkey_toggle != settings.hotkey_toggle || old.hotkey_instant != settings.hotkey_instant {
        hotkeys::apply(&app);
    }
    if old.always_on_top != settings.always_on_top {
        if let Some(w) = window::main_window(&app) {
            let _ = w.set_always_on_top(settings.always_on_top);
        }
    }
    Ok(settings)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GsiInfo {
    pub status: GsiStatus,
    pub listening: bool,
    pub port: u16,
    pub error: Option<String>,
    pub hotkey_errors: Vec<String>,
    pub detected_cfg_dir: Option<String>,
    pub cfg_installed: bool,
}

#[tauri::command]
pub fn gsi_info(s: S) -> GsiInfo {
    let settings = s.settings();
    let g = s.gsi.lock().unwrap_or_else(|e| e.into_inner());
    let dir = settings.cs2_cfg_dir.clone().map(PathBuf::from).or_else(cs2::detect_cfg_dir);
    GsiInfo {
        status: g.status.clone(),
        listening: g.server.is_some(),
        port: g.port,
        error: g.error.clone(),
        hotkey_errors: s.hotkey_errors.lock().unwrap_or_else(|e| e.into_inner()).clone(),
        cfg_installed: dir.as_ref().map(|d| d.join(cs2::CFG_FILE).exists()).unwrap_or(false),
        detected_cfg_dir: dir.map(|d| d.to_string_lossy().into_owned()),
    }
}

#[tauri::command]
pub fn gsi_cfg_preview(s: S) -> String {
    let st = s.settings();
    gsi::cfg_contents(st.gsi_port, &st.gsi_token)
}

/// Write SmokeLab's GSI cfg into the CS2 cfg folder (the only file SmokeLab writes there).
#[tauri::command]
pub fn install_gsi_cfg(s: S, dir: Option<String>) -> AppResult<String> {
    let st = s.settings();
    let dir = dir
        .map(PathBuf::from)
        .or_else(|| st.cs2_cfg_dir.clone().map(PathBuf::from))
        .or_else(cs2::detect_cfg_dir)
        .ok_or_else(|| AppError::invalid("CS2 cfg folder not found. Choose it manually."))?;
    let p = cs2::write_cfg(&dir, &gsi::cfg_contents(st.gsi_port, &st.gsi_token))?;
    {
        let mut w = s.settings.write().unwrap_or_else(|e| e.into_inner());
        w.cs2_cfg_dir = Some(dir.to_string_lossy().into_owned());
        w.save(&s.db)?;
    }
    Ok(p.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn hide_window(app: AppHandle) {
    if let Some(w) = window::main_window(&app) {
        window::hide(&w);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
    pub media_dir: String,
}

#[tauri::command]
pub fn app_info(app: AppHandle, s: S) -> AppResult<AppInfo> {
    Ok(AppInfo {
        version: app.package_info().version.to_string(),
        data_dir: app.path().app_data_dir()?.to_string_lossy().into_owned(),
        media_dir: s.db.media_dir().to_string_lossy().into_owned(),
    })
}
