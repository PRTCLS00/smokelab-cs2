-- Phase 2: offline pro demo analysis.
-- One row per parsed demo file. Tournament, match date and source URL are not
-- stored in a CS2 demo, so they are only ever filled in by the person.
CREATE TABLE demo_imports (
    id             INTEGER PRIMARY KEY,
    sha256         TEXT NOT NULL UNIQUE,
    file_name      TEXT NOT NULL,
    map_id         TEXT NOT NULL REFERENCES maps(id) ON DELETE CASCADE,
    server_name    TEXT,                          -- from the demo header
    game_build     INTEGER,                       -- CS2 build number from the demo header
    team_a         TEXT,                          -- team (clan) names set by the match server
    team_b         TEXT,
    tournament     TEXT,                          -- supplied by the person
    match_date     TEXT,                          -- supplied by the person (YYYY-MM-DD)
    source_url     TEXT,                          -- supplied by the person (e.g. HLTV match page)
    rounds         INTEGER NOT NULL,
    throws         INTEGER NOT NULL,
    spawns_added   INTEGER NOT NULL DEFAULT 0,
    lineups_created INTEGER NOT NULL DEFAULT 0,
    lineups_matched INTEGER NOT NULL DEFAULT 0,
    imported_at    TEXT NOT NULL
);

-- Extra facts recorded per pro throw. All read from the demo.
ALTER TABLE pro_observations ADD COLUMN demo_import_id INTEGER REFERENCES demo_imports(id) ON DELETE CASCADE;
ALTER TABLE pro_observations ADD COLUMN technique TEXT;          -- from movement state at release
ALTER TABLE pro_observations ADD COLUMN throw_strength TEXT;     -- from grenade launch speed (standing throws only)
ALTER TABLE pro_observations ADD COLUMN airborne INTEGER;
ALTER TABLE pro_observations ADD COLUMN crouched INTEGER;
ALTER TABLE pro_observations ADD COLUMN speed REAL;              -- horizontal u/s at release
ALTER TABLE pro_observations ADD COLUMN secs_after_freeze REAL;  -- release time after freeze time ended
ALTER TABLE pro_observations ADD COLUMN flight_ms INTEGER;       -- release to detonation
ALTER TABLE pro_observations ADD COLUMN throw_place TEXT;        -- Valve nav place name
ALTER TABLE pro_observations ADD COLUMN land_place TEXT;
ALTER TABLE pro_observations ADD COLUMN spawn_id INTEGER REFERENCES spawns(id) ON DELETE SET NULL;
ALTER TABLE pro_observations ADD COLUMN spawn_distance REAL;     -- from that round's spawn to the throw spot
ALTER TABLE pro_observations ADD COLUMN game_build INTEGER;
CREATE INDEX idx_obs_demo ON pro_observations(demo_import_id);

-- How many player-rounds in parsed demos started on each spawn.
ALTER TABLE spawns ADD COLUMN demo_sightings INTEGER NOT NULL DEFAULT 0;
