// Typed wrappers around the Rust commands.
import { invoke, convertFileSrc, isTauri } from "@tauri-apps/api/core";
import type * as T from "./types";

export const inDesktop = (): boolean => {
  try {
    return isTauri();
  } catch {
    return false;
  }
};

function call<R>(cmd: string, args?: Record<string, unknown>): Promise<R> {
  if (!inDesktop()) {
    return Promise.reject(new Error("SmokeLab's data lives in the desktop app. Open it with the SmokeLab CS2 executable."));
  }
  return invoke<R>(cmd, args);
}

export const mediaSrc = (absPath?: string | null): string | undefined =>
  absPath && inDesktop() ? convertFileSrc(absPath) : undefined;

export const api = {
  listMaps: () => call<T.MapInfo[]>("list_maps"),
  listSpawns: (mapId: string, side?: T.Side) => call<T.Spawn[]>("list_spawns", { mapId, side }),
  upsertSpawn: (input: T.SpawnInput) => call<number>("upsert_spawn", { input }),
  deleteSpawn: (id: number) => call<void>("delete_spawn", { id }),
  listDestinations: (mapId: string) => call<T.Destination[]>("list_destinations", { mapId }),
  upsertDestination: (input: T.DestinationInput) => call<number>("upsert_destination", { input }),
  deleteDestination: (id: number) => call<void>("delete_destination", { id }),
  setPreferredDestination: (mapId: string, destinationId: number | null) =>
    call<void>("set_preferred_destination", { mapId, destinationId }),
  registerMapVersion: (mapId: string, label: string, notes?: string) =>
    call<number>("register_map_version", { mapId, label, notes }),

  listLineups: (filter: T.LineupFilter) => call<T.LineupSummary[]>("list_lineups", { filter }),
  getLineup: (id: number) => call<T.LineupDetail>("get_lineup", { id }),
  upsertLineup: (input: T.LineupInput) => call<number>("upsert_lineup", { input }),
  deleteLineup: (id: number) => call<void>("delete_lineup", { id }),
  setLineupStatus: (id: number, status: T.Status) => call<void>("set_lineup_status", { id, status }),
  setFavorite: (id: number, favorite: boolean) => call<void>("set_favorite", { id, favorite }),
  setNote: (id: number, body: string) => call<void>("set_note", { id, body }),
  addMedia: (lineupId: number, kind: string, path: string) => call<number>("add_media", { lineupId, kind, path }),
  removeMedia: (mediaId: number) => call<void>("remove_media", { mediaId }),
  setMediaCrop: (mediaId: number, crop: string | null) => call<void>("set_media_crop", { mediaId, crop }),
  instantGrid: (mapId: string, side: T.Side) => call<T.InstantGrid>("instant_grid", { mapId, side }),
  mapOutline: (mapId: string) => call<T.MapCell[]>("map_outline", { mapId }),
  promoteObservation: (id: number) => call<number>("promote_observation", { id }),
  listObservations: (mapId?: string, unmatchedOnly = false) =>
    call<T.ProObservation[]>("list_observations", { mapId, unmatchedOnly }),

  importDemos: (paths: string[], meta: T.DemoMeta) => call<T.DemoImportResult[]>("import_demos", { paths, meta }),
  findDemoFiles: (dir: string) => call<string[]>("find_demo_files", { dir }),
  listDemoImports: () => call<T.DemoImport[]>("list_demo_imports"),
  setDemoMeta: (id: number, meta: T.DemoMeta) => call<void>("set_demo_meta", { id, meta }),
  deleteDemoImport: (id: number) => call<number>("delete_demo_import", { id }),
  importStarterPack: () => call<T.DemoImportResult[]>("import_starter_pack"),

  recordAttempt: (lineupId: number, success: boolean, mode: string) =>
    call<T.Progress>("record_attempt", { lineupId, success, mode }),
  setLevel: (lineupId: number, level: T.Level) => call<void>("set_level", { lineupId, level }),
  trainingOverview: () => call<T.TrainingOverview>("training_overview"),
  examPick: (mapId?: string, excludeId?: number) => call<T.LineupSummary | null>("exam_pick", { mapId, excludeId }),
  dashboardStats: () => call<T.DashboardStats>("dashboard_stats"),

  coverage: () => call<T.MapCoverage[]>("coverage"),
  coverageMarkdown: () => call<string>("coverage_markdown"),
  saveTextFile: (path: string, contents: string) => call<void>("save_text_file", { path, contents }),
  importPack: (path: string) => call<T.ImportResult>("import_pack", { path }),
  exportPack: (dir: string, name: string, mapId: string | null, userOnly: boolean) =>
    call<number>("export_pack", { dir, name, mapId, userOnly }),
  updateHistory: () => call<T.UpdateEntry[]>("update_history"),
  checkForUpdates: () => call<{ configured: boolean; message: string }>("check_for_updates"),

  getSettings: () => call<T.Settings>("get_settings"),
  saveSettings: (settings: T.Settings) => call<T.Settings>("save_settings", { settings }),
  gsiInfo: () => call<T.GsiInfo>("gsi_info"),
  gsiCfgPreview: () => call<string>("gsi_cfg_preview"),
  installGsiCfg: (dir?: string) => call<string>("install_gsi_cfg", { dir }),
  hideWindow: () => call<void>("hide_window"),
  appInfo: () => call<T.AppInfo>("app_info"),
};
