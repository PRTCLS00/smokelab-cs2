# Architecture

```
React + TypeScript UI (src/)  ──invoke──▶  Rust commands (src-tauri/src/commands.rs)
        ▲                                         │
        │ events: round-start, open-instant,      ├─ db/        SQLite (rusqlite, bundled)
        │         gsi-status                      ├─ gsi.rs     GSI payload + round-phase state machine
        └──────────────────────────────────────── ├─ gsi_server.rs  127.0.0.1 HTTP listener (tiny_http)
                                                  ├─ hotkeys.rs global shortcuts
                                                  ├─ window.rs  show without focus (SW_SHOWNOACTIVATE)
                                                  ├─ demo/      offline .dem parser (awpy) + lineup rules
                                                  ├─ cs2.rs     find CS2 cfg folder, write GSI cfg
                                                  └─ srs.rs     spaced repetition
```

## Data model (src-tauri/migrations/001_init.sql)

- `maps`, `map_versions`: map list, pool status, tracked versions. Recording a new version flags lineups
  verified on an older one as `needs_revalidation`.
- `spawns`, `destinations`: spawn numbers and coordinates per side; precise named landing spots.
- `lineups`: grenade, side, destination, optional spawn (instant), technique, movement, timing, measured deployment
  time, difficulty, purpose, quality notes, mistakes, variation group, setpos/setang and parsed throw geometry,
  **status** (`observed`, `recreated`, `verified`, `needs_revalidation`, `outdated`) and **origin**
  (`pro_demo`, `pack`, `user`).
- `lineup_categories`: the 16 categories from the spec.
- `media`: real screenshots/videos (content-addressed files in the app data folder), crop for the magnified
  aim reference, attribution and licence.
- `sources`: where a lineup came from.
- `pro_observations`: one row per grenade found in a parsed pro demo (player, team, tournament, date, round,
  tick, positions, demo hash, source URL, technique, throw strength, flight time, area names, spawn). Pro usage
  counts are computed from these rows, never typed in.
- `demo_imports`: one row per parsed demo file (SHA-256, teams, build, and the tournament/date/URL you entered).
- `progress`, `attempts`, `favorites`, `personal_notes`: learning state.
- `settings`, `map_preferences` (remembered destination per map), `update_history`.

## Round-start flow

CS2 posts JSON to `http://127.0.0.1:<port>/` → token checked → `Tracker` detects a transition into
`round.phase = freezetime` (not in warmup) → if the local player is T (or CT when enabled) the window is shown
without activation and the UI routes to `/instant/<map>?side=T`. On `freezetime → live` the window hides, but only
if SmokeLab showed itself; touching a hotkey hands control back to you. The player's team is only trusted when
`player.steamid == provider.steamid` (when dead, CS2 reports the spectated player).

## Phases

1. Shell, database, GSI, hotkeys, grid, lineup pages, training basics, pack import/export, coverage (this release).
2. Offline demo parser (Mirage first): downloaded HLTV demos → `pro_observations` → candidate lineups with
   setpos/setang (done, see DEMO_PARSING.md).
3. Capture/verify workflow, crop and annotate tools, custom spawn diagrams, richer editor.
4. Online database feed, radar with trajectories (from the user's CS2 overview files), signed installer, polish.
