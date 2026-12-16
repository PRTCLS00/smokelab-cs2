//! Data types shared between the database layer and the frontend (camelCase JSON).
use serde::{Deserialize, Serialize};

pub const SIDES: &[&str] = &["T", "CT"];
pub const GRENADES: &[&str] = &["smoke", "flash", "molotov", "incendiary", "he", "decoy"];
pub const STATUSES: &[&str] = &["observed", "recreated", "verified", "needs_revalidation", "outdated"];
pub const CATEGORIES: &[&str] = &[
    "instant", "standard", "advanced", "waterfall", "deep", "one_way", "execute", "retake",
    "defensive", "fake_execute", "pop_flash", "support_flash", "molotov", "incendiary", "he",
    "extinguish",
];
pub const TECHNIQUES: &[&str] = &[
    "left_click", "right_click", "left_right_click", "jump_throw", "run_jump_throw",
    "walk_jump_throw", "run_throw", "walk_throw", "crouch_throw", "crouch_jump_throw", "other",
];
pub const MEDIA_KINDS: &[&str] =
    &["standing", "aim", "aim_zoom", "landing", "coverage_t", "coverage_ct", "video", "other"];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapInfo {
    pub id: String,
    pub name: String,
    pub internal_name: String,
    pub pool_status: String,
    pub pool_note: Option<String>,
    pub pool_checked_at: Option<String>,
    pub sort_order: i64,
    pub current_version: Option<String>,
    pub lineup_count: i64,
    pub verified_count: i64,
    pub spawn_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Spawn {
    pub id: i64,
    pub map_id: String,
    pub side: String,
    pub spawn_number: i64,
    pub label: Option<String>,
    pub pos_x: Option<f64>,
    pub pos_y: Option<f64>,
    pub pos_z: Option<f64>,
    pub yaw: Option<f64>,
    pub origin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnInput {
    pub id: Option<i64>,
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
pub struct Destination {
    pub id: i64,
    pub map_id: String,
    pub name: String,
    pub area: Option<String>,
    pub description: Option<String>,
    pub lineup_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DestinationInput {
    pub id: Option<i64>,
    pub map_id: String,
    pub name: String,
    pub area: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineupFilter {
    pub map_id: Option<String>,
    pub side: Option<String>,
    pub grenade: Option<String>,
    pub category: Option<String>,
    pub destination_id: Option<i64>,
    pub area: Option<String>,
    pub max_difficulty: Option<i64>,
    pub statuses: Option<Vec<String>>,
    pub pro_only: Option<bool>,
    /// Only lineups a pro used within this many days (by the match dates you entered).
    pub pro_within_days: Option<i64>,
    pub favorites_only: Option<bool>,
    pub hide_mastered: Option<bool>,
    pub unmastered_only: Option<bool>,
    pub instant_only: Option<bool>,
    pub user_only: Option<bool>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineupSummary {
    pub id: i64,
    pub uuid: String,
    pub map_id: String,
    pub side: String,
    pub grenade: String,
    pub title: String,
    pub destination_id: Option<i64>,
    pub destination_name: Option<String>,
    pub area: Option<String>,
    pub spawn_id: Option<i64>,
    pub spawn_number: Option<i64>,
    pub is_instant: bool,
    pub throw_technique: Option<String>,
    pub movement: Option<String>,
    pub difficulty: Option<i64>,
    pub status: String,
    pub origin: String,
    pub categories: Vec<String>,
    pub pro_observation_count: i64,
    pub last_pro_observation: Option<String>,
    pub aim_image: Option<String>,
    pub favorite: bool,
    pub level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Media {
    pub id: i64,
    pub kind: String,
    pub path: String, // absolute path, for convertFileSrc
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub origin: String,
    pub attribution: Option<String>,
    pub license: Option<String>,
    pub crop: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceRef {
    pub id: Option<i64>,
    pub kind: String,
    pub url: Option<String>,
    pub title: Option<String>,
    pub author: Option<String>,
    pub license: Option<String>,
    pub accessed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProObservation {
    pub id: Option<i64>,
    pub map_id: String,
    pub grenade: String,
    pub side: Option<String>,
    pub player: String,
    pub steam_id: Option<String>,
    pub team: Option<String>,
    pub opponent: Option<String>,
    pub tournament: Option<String>,
    pub match_date: Option<String>,
    pub round_number: Option<i64>,
    pub tick: Option<i64>,
    pub throw_x: Option<f64>,
    pub throw_y: Option<f64>,
    pub throw_z: Option<f64>,
    pub pitch: Option<f64>,
    pub yaw: Option<f64>,
    pub land_x: Option<f64>,
    pub land_y: Option<f64>,
    pub land_z: Option<f64>,
    pub demo_file: Option<String>,
    pub demo_sha256: Option<String>,
    pub source_url: Option<String>,
    pub lineup_uuid: Option<String>,
    // Phase 2 demo facts (absent in packs made before phase 2).
    #[serde(default)]
    pub technique: Option<String>,
    #[serde(default)]
    pub throw_strength: Option<String>,
    #[serde(default)]
    pub airborne: Option<bool>,
    #[serde(default)]
    pub crouched: Option<bool>,
    #[serde(default)]
    pub speed: Option<f64>,
    #[serde(default)]
    pub secs_after_freeze: Option<f64>,
    #[serde(default)]
    pub flight_ms: Option<i64>,
    #[serde(default)]
    pub throw_place: Option<String>,
    #[serde(default)]
    pub land_place: Option<String>,
    #[serde(default)]
    pub spawn_distance: Option<f64>,
    #[serde(default)]
    pub game_build: Option<i64>,
    #[serde(default)]
    pub trajectory: Option<Vec<[i32; 3]>>,
    #[serde(default)]
    pub land_elevation: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub level: String,
    pub success_count: i64,
    pub fail_count: i64,
    pub repetitions: i64,
    pub ease_factor: f64,
    pub interval_days: f64,
    pub due_at: Option<String>,
    pub last_practiced_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineupDetail {
    pub summary: LineupSummary,
    pub spawn: Option<Spawn>,
    pub timing: Option<String>,
    pub deployment_time_ms: Option<i64>,
    pub tactical_purpose: Option<String>,
    pub common_mistakes: Option<String>,
    pub quality_notes: Option<String>,
    pub variant_group: Option<String>,
    pub variant_notes: Option<String>,
    pub setpos: Option<String>,
    pub setang: Option<String>,
    pub map_version: Option<String>,
    pub verified_at: Option<String>,
    pub verified_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub media: Vec<Media>,
    pub sources: Vec<SourceRef>,
    pub observations: Vec<ProObservation>,
    pub variations: Vec<LineupSummary>,
    pub progress: Progress,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineupInput {
    pub id: Option<i64>,
    pub uuid: Option<String>,
    pub map_id: String,
    pub side: String,
    pub grenade: String,
    pub title: String,
    pub destination_id: Option<i64>,
    pub spawn_id: Option<i64>,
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
    pub categories: Vec<String>,
    pub sources: Vec<SourceRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstantGrid {
    pub map_id: String,
    pub side: String,
    pub spawns: Vec<Spawn>,
    pub destinations: Vec<Destination>,
    pub lineups: Vec<LineupSummary>,
    pub preferred_destination_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnRef {
    pub side: String,
    pub spawn_number: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DestinationCoverage {
    pub destination_id: i64,
    pub name: String,
    pub area: Option<String>,
    pub verified: i64,
    pub observed: i64,
    pub total: i64,
    pub instant_spawns_verified: Vec<SpawnRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapCoverage {
    pub map_id: String,
    pub name: String,
    pub pool_status: String,
    pub t_spawns: i64,
    pub ct_spawns: i64,
    pub lineups_total: i64,
    pub observed: i64,
    pub recreated: i64,
    pub verified: i64,
    pub needs_revalidation: i64,
    pub outdated: i64,
    pub pro_observations: i64,
    pub demos_parsed: i64,
    pub with_screenshots: i64,
    pub spawns_without_verified_instant: Vec<SpawnRef>,
    pub destinations: Vec<DestinationCoverage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapMastery {
    pub map_id: String,
    pub name: String,
    pub total: i64,
    pub unlearned: i64,
    pub learning: i64,
    pub practicing: i64,
    pub mastered: i64,
    pub mastery_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrainingOverview {
    pub maps: Vec<MapMastery>,
    pub due: Vec<LineupSummary>,
    pub recent: Vec<LineupSummary>,
    pub total_attempts: i64,
    pub success_rate: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEntry {
    pub id: i64,
    pub kind: String,
    pub source: Option<String>,
    pub version: Option<String>,
    pub summary: String,
    pub added: i64,
    pub updated: i64,
    pub skipped: i64,
    pub flagged: i64,
    pub at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub added: i64,
    pub updated: i64,
    pub duplicates: i64,
    pub observations_added: i64,
    pub media_copied: i64,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardStats {
    pub maps: i64,
    pub lineups: i64,
    pub verified: i64,
    pub observed: i64,
    pub pro_observations: i64,
    pub favorites: i64,
    pub mastered: i64,
    pub due_now: i64,
    pub last_update: Option<UpdateEntry>,
}

pub fn check_enum(field: &str, value: &str, allowed: &[&str]) -> crate::error::AppResult<()> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(crate::error::AppError::invalid(format!("invalid {field}: {value}")))
    }
}

/// What the person knows about a demo that the demo itself does not record.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoMeta {
    pub tournament: Option<String>,
    pub match_date: Option<String>,
    pub source_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoImport {
    pub id: i64,
    pub sha256: String,
    pub file_name: String,
    pub map_id: String,
    pub server_name: Option<String>,
    pub game_build: Option<i64>,
    pub team_a: Option<String>,
    pub team_b: Option<String>,
    pub tournament: Option<String>,
    pub match_date: Option<String>,
    pub source_url: Option<String>,
    pub rounds: i64,
    pub throws: i64,
    pub spawns_added: i64,
    pub lineups_created: i64,
    pub lineups_matched: i64,
    pub imported_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoImportResult {
    pub file_name: String,
    pub map_id: Option<String>,
    pub demo_import_id: Option<i64>,
    /// The same file (by SHA-256) was imported before; nothing changed.
    pub already_imported: bool,
    /// Imported before by an older parser version and read again now.
    pub reparsed: bool,
    pub teams: Vec<String>,
    pub rounds: i64,
    pub throws: i64,
    pub observations_added: i64,
    pub lineups_created: i64,
    pub lineups_matched: i64,
    /// Throws kept as observations only (moving throws seen once).
    pub unlinked: i64,
    pub instant_candidates: i64,
    pub spawns_added: i64,
    pub spawns_seen: i64,
    pub warnings: Vec<String>,
    pub error: Option<String>,
}
