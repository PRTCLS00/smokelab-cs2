# SmokeLab CS2

A second-monitor companion for learning professional Counter-Strike 2 utility lineups.
Windows desktop app built with Tauri 2 (Rust), React and TypeScript, with a local SQLite database.
Offline, no account, no subscription.

> **Status: phase 2 of 4.** The app shell, database, Game State Integration, instant smoke grid,
> lineup pages, training, a basic lineup editor and the offline pro demo parser work. The lineup database ships **empty on purpose**:
> SmokeLab never invents lineups, screenshots or pro statistics. See [docs/CHECKLIST.md](docs/CHECKLIST.md).

## What it does today

- **Instant Smokes**: every spawn of a map and side at once, each with its instant lineups (aim screenshot,
  technique, movement, difficulty, pro usage, trust status). Destination filter remembered per map. Spawns with no
  verified instant smoke are flagged. Click any lineup to enlarge it.
- **Automatic round-start display (optional)**: with Valve's Game State Integration, SmokeLab opens the current
  map's grid when a T-side freeze time starts and hides again when it ends, without stealing focus from CS2.
- **Manual hotkeys**: show/hide (`Ctrl+Alt+S`) and open the grid for the current map (`Ctrl+Alt+G`), configurable.
- **Lineup pages**: standing, aiming, magnified aim, landing and coverage screenshots, video, technique, timing,
  measured deployment time, tactical purpose, smoke quality, common mistakes, variations, pro references, verification date.
- **Trust levels**: `Seen in pro demo` → `Recreated` → `Verified`, plus `Re-check` after a map update and `Outdated`.
- **Training**: Unlearned / Learning / Practicing / Mastered, spaced repetition from your real in-game attempts,
  map mastery, Memory mode (hide aim references) and Exam mode.
- **Lineup packs**: import/export folders of lineups plus media, with duplicate detection. This is the database
  update path until the online feed exists.
- **Pro demo parser**: drop downloaded `.dem` files on the Pro Lineups page. Every grenade is recorded with
  player, team, round, throw spot, aim, technique and landing; spawns come from round starts; throws become
  candidate lineups with a ready setpos/setang to recreate and verify. See [docs/DEMO_PARSING.md](docs/DEMO_PARSING.md).
- **Coverage report**: per map, destination and spawn, exported as Markdown.

## What it will never do

No player position tracking, game memory access, DLL injection, rendering hooks, screen capture of the game,
in-game markers, automated aiming/movement/throws or anti-cheat bypasses. GSI is configured for `provider`,
`map`, `round` and `player_id` only (never position).

## Docs

- [Installation](docs/INSTALL.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Pro demo parsing](docs/DEMO_PARSING.md)
- [Lineup pack format](docs/PACK_FORMAT.md)
- [Map pool sources](docs/MAP_POOL.md)
- [Development checklist and roadmap](docs/CHECKLIST.md)
- [Testing results](docs/TESTING.md)
- [Coverage report](docs/COVERAGE.md) and [unverified lineups](docs/UNVERIFIED.md)

## Develop

```bash
npm install
npm run tauri dev       # run the app
npm test                # frontend tests
cd src-tauri && cargo test
npm run tauri build     # Windows installers (on Windows)
```

## Third-party code

Demo parsing uses [awpy](https://github.com/pnxenopoulos/awpy) by Peter Xenopoulos, MIT licence.
