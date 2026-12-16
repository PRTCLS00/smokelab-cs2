-- Lineup page map: grenade paths and a map outline, both read from demos.
ALTER TABLE pro_observations ADD COLUMN trajectory TEXT;      -- JSON [[x,y,z],...] about every 8 ticks
ALTER TABLE pro_observations ADD COLUMN land_elevation REAL;  -- landing height above the floor below it

-- Where players walked, from parsed demos: 32x32u squares per 96u height band.
CREATE TABLE map_cells (
    map_id TEXT NOT NULL REFERENCES maps(id) ON DELETE CASCADE,
    cx     INTEGER NOT NULL,
    cy     INTEGER NOT NULL,
    zb     INTEGER NOT NULL,   -- height band (z / 96)
    z      INTEGER NOT NULL,
    place  TEXT,
    PRIMARY KEY (map_id, cx, cy, zb)
) WITHOUT ROWID;

-- Which parser version read each demo. Demos read by an older version are
-- re-read when the same file is imported again (names, paths, heights).
ALTER TABLE demo_imports ADD COLUMN parser_version INTEGER NOT NULL DEFAULT 1;
