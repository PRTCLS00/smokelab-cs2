# Map pool (checked 2026-12-16)

Premier Season 5 Active Duty pool, in effect since 2026-07-08:
Ancient, Anubis, Cache, Dust II, Inferno, Mirage, Nuke.

Recent changes:

| Date | Added | Removed |
|---|---|---|
| 2026-07-08 | Cache | Overpass |
| 2026-01-21 | Anubis | Train |
| 2025-07-16 | Overpass | Anubis |
| 2025-01-28 | Train | Vertigo |

Overpass, Train and Vertigo are shipped as "Former Active Duty" maps so lineups for them still work.
FACEIT generally follows the Active Duty pool; that was not separately confirmed.

Sources:
- https://alviran.net/blog/cs2-map-pool-2026-active-duty-history/
- https://noping.com/blog/cs2-muda-o-map-pool-cache-volta-na-season-5-e-overpass-esta-fora-veja-todos-os-mapas

Adding a map is one row in `maps` (see `src-tauri/migrations/002_seed_maps.sql`); add a new numbered
migration for future pool changes.
