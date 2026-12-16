-- SmokeLab CS2 schema v1
-- Design rules (from the product spec):
--  * No invented data. Every lineup carries a status that separates
--    "observed in a pro demo" from "recreated" and "verified in-game".
--  * Pro usage frequency is never stored as a number someone typed in:
--    it is computed from rows in pro_observations.
--  * Media are real CS2 screenshots/videos captured or imported by the user
--    (or shipped in a pack with attribution). Files live in the app data dir.

PRAGMA foreign_keys = ON;

-- ---------------------------------------------------------------- maps
CREATE TABLE maps (
    id              TEXT PRIMARY KEY,            -- 'ancient'
    name            TEXT NOT NULL,               -- 'Ancient'
    internal_name   TEXT NOT NULL UNIQUE,        -- 'de_ancient'
    pool_status     TEXT NOT NULL CHECK (pool_status IN ('active_duty','reserve','retired','community')),
    pool_note       TEXT,                        -- where the pool status was checked
    pool_checked_at TEXT,                        -- ISO date the pool status was checked
    sort_order      INTEGER NOT NULL DEFAULT 100,
    -- Radar overview transform. Left NULL until read from the user's own
    -- CS2 install (resource/overviews/<map>.txt). Never guessed.
    radar_pos_x     REAL,
    radar_pos_y     REAL,
    radar_scale     REAL,
    radar_image     TEXT,                        -- path relative to media dir
    current_version_id INTEGER REFERENCES map_versions(id) ON DELETE SET NULL
);

CREATE TABLE map_versions (
    id          INTEGER PRIMARY KEY,
    map_id      TEXT NOT NULL REFERENCES maps(id) ON DELETE CASCADE,
    label       TEXT NOT NULL,                   -- e.g. Valve patch date or build id
    build_id    TEXT,
    released_at TEXT,
    detected_at TEXT NOT NULL,
    notes       TEXT,
    UNIQUE (map_id, label)
);

-- ---------------------------------------------------------------- places
CREATE TABLE spawns (
    id            INTEGER PRIMARY KEY,
    map_id        TEXT NOT NULL REFERENCES maps(id) ON DELETE CASCADE,
    side          TEXT NOT NULL CHECK (side IN ('T','CT')),
    spawn_number  INTEGER NOT NULL,
    label         TEXT,
    pos_x REAL, pos_y REAL, pos_z REAL,          -- world coordinates (from demos / setpos)
    yaw           REAL,
    origin        TEXT NOT NULL CHECK (origin IN ('demo','user','pack')),
    map_version_id INTEGER REFERENCES map_versions(id) ON DELETE SET NULL,
    created_at    TEXT NOT NULL,
    UNIQUE (map_id, side, spawn_number)
);

CREATE TABLE destinations (
    id        INTEGER PRIMARY KEY,
    map_id    TEXT NOT NULL REFERENCES maps(id) ON DELETE CASCADE,
    name      TEXT NOT NULL,                     -- 'Mid Doors (top of frame)'
    area      TEXT,                              -- 'A', 'B', 'Mid', 'Connector' ...
    description TEXT,
    pos_x REAL, pos_y REAL, pos_z REAL,
    created_at TEXT NOT NULL,
    UNIQUE (map_id, name)
);

-- ---------------------------------------------------------------- lineups
CREATE TABLE lineups (
    id              INTEGER PRIMARY KEY,
    uuid            TEXT NOT NULL UNIQUE,
    map_id          TEXT NOT NULL REFERENCES maps(id) ON DELETE CASCADE,
    side            TEXT NOT NULL CHECK (side IN ('T','CT')),
    grenade         TEXT NOT NULL CHECK (grenade IN ('smoke','flash','molotov','incendiary','he','decoy')),
    title           TEXT NOT NULL,
    destination_id  INTEGER REFERENCES destinations(id) ON DELETE SET NULL,
    spawn_id        INTEGER REFERENCES spawns(id) ON DELETE SET NULL,   -- set for instant spawn lineups
    is_instant      INTEGER NOT NULL DEFAULT 0,
    -- execution
    throw_technique TEXT CHECK (throw_technique IN (
        'left_click','right_click','left_right_click',
        'jump_throw','run_jump_throw','walk_jump_throw',
        'run_throw','walk_throw','crouch_throw','crouch_jump_throw','other')),
    movement        TEXT,                        -- e.g. "Walk forward 1 step, then jump-throw"
    timing          TEXT,
    deployment_time_ms INTEGER,                  -- only when measured/verified
    difficulty      INTEGER CHECK (difficulty BETWEEN 1 AND 5),
    -- knowledge
    tactical_purpose TEXT,
    common_mistakes  TEXT,
    quality_notes    TEXT,                       -- landing height, gaps, one-way, depth...
    variant_group    TEXT,                       -- lineups sharing a group are variations of each other
    variant_notes    TEXT,                       -- how this variation differs
    -- geometry (from demos or setpos)
    setpos          TEXT,                        -- 'setpos x y z'
    setang          TEXT,                        -- 'setang pitch yaw 0'
    throw_x REAL, throw_y REAL, throw_z REAL,
    pitch REAL, yaw REAL,
    land_x REAL, land_y REAL, land_z REAL,
    -- provenance and trust
    status          TEXT NOT NULL CHECK (status IN ('observed','recreated','verified','needs_revalidation','outdated')),
    origin          TEXT NOT NULL CHECK (origin IN ('pro_demo','pack','user')),
    map_version_id  INTEGER REFERENCES map_versions(id) ON DELETE SET NULL,
    verified_at     TEXT,
    verified_by     TEXT CHECK (verified_by IN ('user','community')),
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE INDEX idx_lineups_map ON lineups(map_id, side, grenade);
CREATE INDEX idx_lineups_instant ON lineups(map_id, is_instant, spawn_id);

CREATE TABLE lineup_categories (
    lineup_id INTEGER NOT NULL REFERENCES lineups(id) ON DELETE CASCADE,
    category  TEXT NOT NULL CHECK (category IN (
        'instant','standard','advanced','waterfall','deep','one_way',
        'execute','retake','defensive','fake_execute',
        'pop_flash','support_flash','molotov','incendiary','he','extinguish')),
    PRIMARY KEY (lineup_id, category)
);

CREATE TABLE media (
    id          INTEGER PRIMARY KEY,
    lineup_id   INTEGER NOT NULL REFERENCES lineups(id) ON DELETE CASCADE,
    kind        TEXT NOT NULL CHECK (kind IN ('standing','aim','aim_zoom','landing','coverage_t','coverage_ct','video','other')),
    file_path   TEXT NOT NULL,                   -- relative to the app media dir
    sha256      TEXT,
    width INTEGER, height INTEGER,
    origin      TEXT NOT NULL CHECK (origin IN ('user_capture','user_import','pack')),
    attribution TEXT,
    license     TEXT,
    crop        TEXT,                            -- JSON {x,y,w,h} for magnified aim reference
    annotations TEXT,                            -- JSON, phase 3 editor
    created_at  TEXT NOT NULL
);
CREATE INDEX idx_media_lineup ON media(lineup_id, kind);

CREATE TABLE sources (
    id          INTEGER PRIMARY KEY,
    lineup_id   INTEGER NOT NULL REFERENCES lineups(id) ON DELETE CASCADE,
    kind        TEXT NOT NULL CHECK (kind IN ('hltv_demo','video','article','database','stream','user')),
    url         TEXT,
    title       TEXT,
    author      TEXT,
    license     TEXT,
    accessed_at TEXT
);

-- One row per grenade actually seen in a parsed professional demo.
CREATE TABLE pro_observations (
    id            INTEGER PRIMARY KEY,
    lineup_id     INTEGER REFERENCES lineups(id) ON DELETE SET NULL,
    map_id        TEXT NOT NULL REFERENCES maps(id) ON DELETE CASCADE,
    grenade       TEXT NOT NULL,
    side          TEXT CHECK (side IN ('T','CT')),
    player        TEXT NOT NULL,
    steam_id      TEXT,
    team          TEXT,
    opponent      TEXT,
    tournament    TEXT,
    match_date    TEXT,
    round_number  INTEGER,
    tick          INTEGER,
    throw_x REAL, throw_y REAL, throw_z REAL,
    pitch REAL, yaw REAL,
    land_x REAL, land_y REAL, land_z REAL,
    demo_file     TEXT,
    demo_sha256   TEXT,
    source_url    TEXT,
    map_version_id INTEGER REFERENCES map_versions(id) ON DELETE SET NULL,
    imported_at   TEXT NOT NULL,
    UNIQUE (demo_sha256, tick, steam_id, grenade)
);
CREATE INDEX idx_obs_lineup ON pro_observations(lineup_id);
CREATE INDEX idx_obs_map ON pro_observations(map_id, grenade);

-- ---------------------------------------------------------------- learning
CREATE TABLE progress (
    lineup_id        INTEGER PRIMARY KEY REFERENCES lineups(id) ON DELETE CASCADE,
    level            TEXT NOT NULL DEFAULT 'unlearned' CHECK (level IN ('unlearned','learning','practicing','mastered')),
    success_count    INTEGER NOT NULL DEFAULT 0,
    fail_count       INTEGER NOT NULL DEFAULT 0,
    repetitions      INTEGER NOT NULL DEFAULT 0,
    ease_factor      REAL NOT NULL DEFAULT 2.5,
    interval_days    REAL NOT NULL DEFAULT 0,
    due_at           TEXT,
    last_practiced_at TEXT
);

CREATE TABLE attempts (
    id         INTEGER PRIMARY KEY,
    lineup_id  INTEGER NOT NULL REFERENCES lineups(id) ON DELETE CASCADE,
    success    INTEGER NOT NULL,
    mode       TEXT NOT NULL CHECK (mode IN ('reference','memory','exam','free')),
    at         TEXT NOT NULL
);
CREATE INDEX idx_attempts_lineup ON attempts(lineup_id, at);

CREATE TABLE favorites (
    lineup_id INTEGER PRIMARY KEY REFERENCES lineups(id) ON DELETE CASCADE,
    added_at  TEXT NOT NULL
);

CREATE TABLE personal_notes (
    lineup_id  INTEGER PRIMARY KEY REFERENCES lineups(id) ON DELETE CASCADE,
    body       TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- ---------------------------------------------------------------- app state
CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL                          -- JSON
);

CREATE TABLE map_preferences (
    map_id                  TEXT PRIMARY KEY REFERENCES maps(id) ON DELETE CASCADE,
    preferred_destination_id INTEGER REFERENCES destinations(id) ON DELETE SET NULL
);

CREATE TABLE update_history (
    id       INTEGER PRIMARY KEY,
    kind     TEXT NOT NULL CHECK (kind IN ('pack_import','demo_import','map_version','manual')),
    source   TEXT,
    version  TEXT,
    summary  TEXT NOT NULL,
    added    INTEGER NOT NULL DEFAULT 0,
    updated  INTEGER NOT NULL DEFAULT 0,
    skipped  INTEGER NOT NULL DEFAULT 0,
    flagged  INTEGER NOT NULL DEFAULT 0,
    at       TEXT NOT NULL
);
