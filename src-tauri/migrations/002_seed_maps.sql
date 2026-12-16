-- Map list only: names and Valve internal map names (facts).
-- Pool status checked 2026-12-16: Premier Season 5 (since 2026-07-08) Active Duty pool is
-- Ancient, Anubis, Cache, Dust II, Inferno, Mirage, Nuke. Overpass, Train and Vertigo were
-- previous Active Duty maps. Sources recorded in docs/MAP_POOL.md.
-- Mirage and Dust II sort last on purpose (the user rarely plays them).
INSERT INTO maps (id, name, internal_name, pool_status, pool_note, pool_checked_at, sort_order) VALUES
 ('ancient',  'Ancient',  'de_ancient',  'active_duty', 'Premier Season 5 Active Duty', '2026-12-16', 10),
 ('anubis',   'Anubis',   'de_anubis',   'active_duty', 'Premier Season 5 Active Duty (re-added 2026-01-21)', '2026-12-16', 20),
 ('cache',    'Cache',    'de_cache',    'active_duty', 'Premier Season 5 Active Duty (added 2026-07-08)', '2026-12-16', 30),
 ('inferno',  'Inferno',  'de_inferno',  'active_duty', 'Premier Season 5 Active Duty', '2026-12-16', 40),
 ('nuke',     'Nuke',     'de_nuke',     'active_duty', 'Premier Season 5 Active Duty', '2026-12-16', 50),
 ('mirage',   'Mirage',   'de_mirage',   'active_duty', 'Premier Season 5 Active Duty', '2026-12-16', 80),
 ('dust2',    'Dust II',  'de_dust2',    'active_duty', 'Premier Season 5 Active Duty', '2026-12-16', 90),
 ('overpass', 'Overpass', 'de_overpass', 'reserve',     'Removed from Active Duty 2026-07-08', '2026-12-16', 110),
 ('train',    'Train',    'de_train',    'reserve',     'Removed from Active Duty 2026-01-21', '2026-12-16', 120),
 ('vertigo',  'Vertigo',  'de_vertigo',  'reserve',     'Removed from Active Duty 2025-01-28', '2026-12-16', 130);
