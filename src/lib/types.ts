// Mirrors src-tauri/src/models.rs (camelCase JSON).
export type Side = "T" | "CT";
export type Grenade = "smoke" | "flash" | "molotov" | "incendiary" | "he" | "decoy";
export type Status = "observed" | "recreated" | "verified" | "needs_revalidation" | "outdated";
export type Level = "unlearned" | "learning" | "practicing" | "mastered";
export type LearningMode = "reference" | "memory" | "exam";

export interface MapInfo {
  id: string;
  name: string;
  internalName: string;
  poolStatus: "active_duty" | "reserve" | "retired" | "community";
  poolNote?: string | null;
  poolCheckedAt?: string | null;
  sortOrder: number;
  currentVersion?: string | null;
  lineupCount: number;
  verifiedCount: number;
  spawnCount: number;
}

export interface Spawn {
  id: number;
  mapId: string;
  side: Side;
  spawnNumber: number;
  label?: string | null;
  posX?: number | null;
  posY?: number | null;
  posZ?: number | null;
  yaw?: number | null;
  origin: string;
}

export interface SpawnInput {
  id?: number | null;
  mapId: string;
  side: Side;
  spawnNumber: number;
  label?: string | null;
  posX?: number | null;
  posY?: number | null;
  posZ?: number | null;
  yaw?: number | null;
}

export interface Destination {
  id: number;
  mapId: string;
  name: string;
  area?: string | null;
  description?: string | null;
  lineupCount: number;
}

export interface DestinationInput {
  id?: number | null;
  mapId: string;
  name: string;
  area?: string | null;
  description?: string | null;
}

export interface LineupFilter {
  mapId?: string;
  side?: Side;
  grenade?: Grenade;
  category?: string;
  destinationId?: number;
  area?: string;
  maxDifficulty?: number;
  statuses?: Status[];
  proOnly?: boolean;
  proWithinDays?: number;
  favoritesOnly?: boolean;
  hideMastered?: boolean;
  unmasteredOnly?: boolean;
  instantOnly?: boolean;
  userOnly?: boolean;
  search?: string;
}

export interface LineupSummary {
  id: number;
  uuid: string;
  mapId: string;
  side: Side;
  grenade: Grenade;
  title: string;
  destinationId?: number | null;
  destinationName?: string | null;
  area?: string | null;
  spawnId?: number | null;
  spawnNumber?: number | null;
  isInstant: boolean;
  throwTechnique?: string | null;
  movement?: string | null;
  difficulty?: number | null;
  status: Status;
  origin: "pro_demo" | "pack" | "user";
  categories: string[];
  proObservationCount: number;
  lastProObservation?: string | null;
  aimImage?: string | null;
  favorite: boolean;
  level: Level;
}

export interface Media {
  id: number;
  kind: string;
  path: string;
  width?: number | null;
  height?: number | null;
  origin: string;
  attribution?: string | null;
  license?: string | null;
  crop?: string | null;
}

export interface SourceRef {
  id?: number | null;
  kind: string;
  url?: string | null;
  title?: string | null;
  author?: string | null;
  license?: string | null;
  accessedAt?: string | null;
}

export interface ProObservation {
  id?: number | null;
  mapId: string;
  grenade: string;
  side?: Side | null;
  player: string;
  steamId?: string | null;
  team?: string | null;
  opponent?: string | null;
  tournament?: string | null;
  matchDate?: string | null;
  roundNumber?: number | null;
  tick?: number | null;
  demoFile?: string | null;
  sourceUrl?: string | null;
  lineupUuid?: string | null;
  throwX?: number | null;
  throwY?: number | null;
  throwZ?: number | null;
  pitch?: number | null;
  yaw?: number | null;
  landX?: number | null;
  landY?: number | null;
  landZ?: number | null;
  demoSha256?: string | null;
  // Read from the demo (phase 2)
  technique?: string | null;
  throwStrength?: string | null;
  airborne?: boolean | null;
  crouched?: boolean | null;
  speed?: number | null;
  secsAfterFreeze?: number | null;
  flightMs?: number | null;
  throwPlace?: string | null;
  landPlace?: string | null;
  spawnDistance?: number | null;
  gameBuild?: number | null;
  /** Recorded grenade path, world coordinates, about every 8 ticks. */
  trajectory?: [number, number, number][] | null;
  /** Landing height above the floor below it (48+ means it sits on something). */
  landElevation?: number | null;
}

/** 32x32 unit square players walked on (x, y = world / 32), from parsed demos. */
export interface MapCell {
  x: number;
  y: number;
  z: number;
  place: string;
}

/** What a demo doesn't record, supplied by you. */
export interface DemoMeta {
  tournament?: string | null;
  matchDate?: string | null;
  sourceUrl?: string | null;
}

export interface DemoImport {
  id: number;
  sha256: string;
  fileName: string;
  mapId: string;
  serverName?: string | null;
  gameBuild?: number | null;
  teamA?: string | null;
  teamB?: string | null;
  tournament?: string | null;
  matchDate?: string | null;
  sourceUrl?: string | null;
  rounds: number;
  throws: number;
  spawnsAdded: number;
  lineupsCreated: number;
  lineupsMatched: number;
  importedAt: string;
}

export interface DemoImportResult {
  fileName: string;
  mapId?: string | null;
  demoImportId?: number | null;
  alreadyImported: boolean;
  reparsed: boolean;
  teams: string[];
  rounds: number;
  throws: number;
  observationsAdded: number;
  lineupsCreated: number;
  lineupsMatched: number;
  unlinked: number;
  instantCandidates: number;
  spawnsAdded: number;
  spawnsSeen: number;
  warnings: string[];
  error?: string | null;
}

export interface DemoProgress {
  index: number;
  total: number;
  fileName: string;
  stage: "reading" | "parsing" | "saving" | "done";
}

export interface Progress {
  level: Level;
  successCount: number;
  failCount: number;
  repetitions: number;
  easeFactor: number;
  intervalDays: number;
  dueAt?: string | null;
  lastPracticedAt?: string | null;
}

export interface LineupDetail {
  summary: LineupSummary;
  spawn?: Spawn | null;
  timing?: string | null;
  deploymentTimeMs?: number | null;
  tacticalPurpose?: string | null;
  commonMistakes?: string | null;
  qualityNotes?: string | null;
  variantGroup?: string | null;
  variantNotes?: string | null;
  setpos?: string | null;
  setang?: string | null;
  mapVersion?: string | null;
  verifiedAt?: string | null;
  verifiedBy?: string | null;
  createdAt: string;
  updatedAt: string;
  media: Media[];
  sources: SourceRef[];
  observations: ProObservation[];
  variations: LineupSummary[];
  progress: Progress;
  note?: string | null;
}

export interface LineupInput {
  id?: number | null;
  mapId: string;
  side: Side;
  grenade: Grenade;
  title: string;
  destinationId?: number | null;
  spawnId?: number | null;
  isInstant: boolean;
  throwTechnique?: string | null;
  movement?: string | null;
  timing?: string | null;
  deploymentTimeMs?: number | null;
  difficulty?: number | null;
  tacticalPurpose?: string | null;
  commonMistakes?: string | null;
  qualityNotes?: string | null;
  variantGroup?: string | null;
  variantNotes?: string | null;
  setpos?: string | null;
  setang?: string | null;
  categories: string[];
  sources: SourceRef[];
}

export interface InstantGrid {
  mapId: string;
  side: Side;
  spawns: Spawn[];
  destinations: Destination[];
  lineups: LineupSummary[];
  preferredDestinationId?: number | null;
}

export interface SpawnRef {
  side: Side;
  spawnNumber: number;
}

export interface DestinationCoverage {
  destinationId: number;
  name: string;
  area?: string | null;
  verified: number;
  observed: number;
  total: number;
  instantSpawnsVerified: SpawnRef[];
}

export interface MapCoverage {
  mapId: string;
  name: string;
  poolStatus: string;
  tSpawns: number;
  ctSpawns: number;
  lineupsTotal: number;
  observed: number;
  recreated: number;
  verified: number;
  needsRevalidation: number;
  outdated: number;
  proObservations: number;
  demosParsed: number;
  withScreenshots: number;
  spawnsWithoutVerifiedInstant: SpawnRef[];
  destinations: DestinationCoverage[];
}

export interface MapMastery {
  mapId: string;
  name: string;
  total: number;
  unlearned: number;
  learning: number;
  practicing: number;
  mastered: number;
  masteryPercent: number;
}

export interface TrainingOverview {
  maps: MapMastery[];
  due: LineupSummary[];
  recent: LineupSummary[];
  totalAttempts: number;
  successRate?: number | null;
}

export interface UpdateEntry {
  id: number;
  kind: string;
  source?: string | null;
  version?: string | null;
  summary: string;
  added: number;
  updated: number;
  skipped: number;
  flagged: number;
  at: string;
}

export interface ImportResult {
  added: number;
  updated: number;
  duplicates: number;
  observationsAdded: number;
  mediaCopied: number;
  warnings: string[];
}

export interface DashboardStats {
  maps: number;
  lineups: number;
  verified: number;
  observed: number;
  proObservations: number;
  favorites: number;
  mastered: number;
  dueNow: number;
  lastUpdate?: UpdateEntry | null;
}

export interface Settings {
  gsiEnabled: boolean;
  gsiPort: number;
  gsiToken: string;
  autoShowT: boolean;
  autoShowCt: boolean;
  autoHideOnLive: boolean;
  alwaysOnTop: boolean;
  hotkeyToggle: string;
  hotkeyInstant: string;
  learningMode: LearningMode;
  hideMastered: boolean;
  cs2CfgDir?: string | null;
  lastMap?: string | null;
  lastSide: Side;
}

export interface GsiStatus {
  connected: boolean;
  mapName?: string | null;
  mapId?: string | null;
  mapPhase?: string | null;
  roundPhase?: string | null;
  round?: number | null;
  team?: string | null;
  lastMessageAt?: string | null;
}

export interface GsiInfo {
  status: GsiStatus;
  listening: boolean;
  port: number;
  error?: string | null;
  hotkeyErrors: string[];
  detectedCfgDir?: string | null;
  cfgInstalled: boolean;
}

export interface RoundStart {
  mapId?: string | null;
  mapName: string;
  side: string;
}

export interface AppInfo {
  version: string;
  dataDir: string;
  mediaDir: string;
}
