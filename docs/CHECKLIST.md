# Development checklist

Legend: [x] done · [~] partial · [ ] not started

## Phase 1: shell, database, GSI, grid (this release)
- [x] Tauri 2 + Rust + React + TypeScript project, Windows bundle config (NSIS + MSI)
- [x] SQLite schema for the whole spec (maps/versions, spawns, destinations, lineups, categories, media, sources,
      pro observations, progress/attempts, favorites, notes, settings, per-map preferences, update history)
- [x] Map list with current Premier pool (checked 2026-12-16) and former Active Duty maps
- [x] Premium dark/orange UI with all 11 navigation sections
- [x] Instant smoke grid: all spawns at once, destination filter remembered per map, flags spawns without a
      verified instant smoke, spawn diagram from real coordinates, enlarge view, compact sidebar
- [x] GSI listener (map, team, round phase only), auto show at T freeze time, optional CT, auto hide, can be disabled,
      config file installer with Steam library detection
- [x] Window shows without stealing focus (Windows SW_SHOWNOACTIVATE), always-on-top option, remembers position
- [x] Configurable global hotkeys
- [x] Lineup detail page with every section from the spec; empty slots say "Not captured yet"
- [x] Trust statuses separating "seen in pro demo", "recreated" and "verified"; verification date and map version
- [x] Map version tracking with automatic re-check flags
- [x] Training: 4 levels, attempts, spaced repetition, mastery per map, due list, recent, Memory mode, Exam mode
- [x] Favorites, personal notes, hide mastered
- [x] Basic lineup editor (create/correct, categories, sources, setpos/setang), attach screenshots/videos,
      magnified aim point
- [x] Spawn and destination management per map
- [x] Lineup pack import/export with duplicate detection; update history
- [x] Coverage report (in app + Markdown export)
- [x] Honest "Check for updates" (says no online source is configured)
- [x] Tests: 30 Rust, 4 frontend; Windows compile check; GitHub Actions for Windows installers

## Phase 2: pro demo parser (Mirage first)
- [ ] Offline `.dem` parser for grenade throws (recorded demos only)
- [ ] Import HLTV demos the user downloaded; record player/team/tournament/date/round/tick
- [ ] Cluster throws into candidate lineups; generate setpos/setang; spawn positions from round starts
- [ ] Usage frequency and "most recent use" from observations; 90-day window filter

## Phase 3: capture, verify, editor
- [ ] Guided capture/verify flow (standing, aim, landing, coverage)
- [ ] Crop, magnify, annotate screenshots
- [ ] Custom spawn diagrams
- [ ] Bulk editing and corrections

## Phase 4: updates, radar, release
- [ ] Online database feed (signed packs) + scheduled checks, "recently popular" view
- [ ] Interactive radar from the user's CS2 overview files: trajectories, filters, zoom and pan
- [ ] Code-signed installer, auto-update of the app
- [ ] User guide with screenshots

## Known limits
- The database starts empty by design: no invented lineups, screenshots or stats.
- Map tiles are decorative gradients; no Valve imagery is redistributed.
- The installer isn't code-signed yet (SmartScreen warning).
