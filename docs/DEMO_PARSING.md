# Pro demo parsing (phase 2)

SmokeLab reads recorded CS2 match demos (`.dem` files) that **you download yourself** and turns every grenade
in them into data you can trust: who threw it, for which team, in which round, from where, with which aim,
how, and where it landed. It never touches a running game.

## Getting demos

1. Open a match page on HLTV (or FACEIT, ESEA...) and download the demo. HLTV calls it **GOTV Demo**.
2. HLTV demos come as `.rar` archives. Extract them (Windows 11 File Explorer opens `.rar` natively).
3. In SmokeLab, open **Pro Lineups** and drop the `.dem` files on the window, or use **Choose demo files…** or
   **Import a folder…**.
4. Optionally fill in the tournament, match date and source page. A CS2 demo does not contain them, so SmokeLab
   never fills them in by itself. You can edit them later in the **Parsed demos** table. The match date drives
   the "Pros used it in the last 90 days" filter.

SmokeLab does not download demos automatically. HLTV uses bot protection and has no public download API, so an automatic
feed would be unreliable and against the spirit of the site.
Importing a file takes about 10 seconds per map.

## What is read from a demo

| Fact | Where it comes from |
|---|---|
| Map, server name, CS2 build | demo header |
| Team names | the clan names the tournament server set (`CCSTeam::m_szClanTeamname`) |
| Player name, Steam ID, side | player controller entities |
| Rounds, freeze-time end | game rules state |
| Release tick, position, view angles | the `weapon_fire` event of the grenade |
| Movement at release (airborne, crouched, walking, speed) | player pawn state at that tick |
| Take-off spot of jump throws | last on-ground position in the 1 s before release |
| Throw strength (left / both / right click) | grenade launch speed, standing throws only (see below) |
| Landing point and time | smoke cloud / fire start, or the end of the grenade's trajectory |
| Area names ("Top of Mid", "Snipers Nest") | the game's own nav place names, taken from player positions in the same demo |
| Spawn positions | every player's position at the last tick of freeze time |

Parsing uses [awpy](https://github.com/pnxenopoulos/awpy) (MIT licence, pure Rust).

### Throw strength

CS2 launches a grenade at 675 u/s for a left click, 438.75 u/s for left+right and 202.5 u/s for a right click
(plus 1.25x the player's own velocity). On the B8 vs Vitality Mirage demo, standing throws clustered at
660–679, 430–460 and 190–199 u/s. SmokeLab only labels the strength when a standing throw is within 8% of one
of those values; otherwise it says "not clear".

## From throws to candidate lineups

- **Same lineup**: same map, side and grenade, throw spot within 24 units (40 in height), pitch and yaw each
  within 1.5°, landing within 150 units.
- A throw becomes a **candidate lineup** on its own when it was thrown from a standstill (including standing
  jump throws) or from a spawn spot at round start. A throw made on the move is kept as a **pro observation**
  and becomes a candidate when a matching throw appears again (another round or another demo).
- A throw that matches a lineup you already have (even a verified one) adds pro usage to it instead.
- **Instant spawn throw**: released within 32 units of the thrower's spawn, at most 6 s after freeze time ends.
  These go straight into the Instant Smokes grid, linked to their spawn.
- **Destinations** are created from the game's area name where the grenade landed, e.g. "Snipers Nest". Rename or
  split them in the map page for more precise spots.
- **Elevated smokes**: SmokeLab measures how high a smoke settles above the floor below it (the highest spot
  players walked within 96 units). At 48 units or more it sits on a ledge, a box or a door frame, like the
  Dust II Mid Doors "waterfall" smoke. Those get "(elevated)" in the title, the Waterfall smokes category, a
  note in Smoke quality, and they are named after the floor below them (so Mid Doors, not Middle).
- Pro usage is the number of matching throws. "Most recent use" is the latest match date you entered.
- **All other pro throws**: throws that are not a lineup yet are listed under the lineup grid on the Pro Lineups
  page. The same filters and search apply, and **Make a lineup** turns one into a candidate right away.
- Search matches every word separately: "mid door smoke" finds "Smoke to Mid Doors (elevated) from T Spawn".

## Lineup page map

Each lineup page shows an overhead view with where to stand, the recorded grenade path (sampled every 8 ticks)
and where it lands. CS2 keeps its radar images inside packed game files, so instead of reading those the map is
drawn from where players walked in your imported demos (32-unit squares, named with the game's area names). It
fills in as you import more demos of a map. Floors near the throw height are drawn brighter.

## Re-reading old imports

Each import records the parser version. When SmokeLab reads demos differently (version 2 added grenade paths,
landing height and the map outline), importing the same `.dem` again replaces the old import and keeps the
tournament, date and link you typed. Lineups you added screenshots, notes or a favorite to are kept. The
built-in starter matches are updated by themselves on the next launch.

Everything created from a demo has status **Seen in pro demo** and origin **Pro demo**.

## Recreating and verifying (the setpos workflow)

Each candidate shows a **Recreate it from the pro demo** box:

1. Start a private match on the map and paste the practice settings into the console:
   `sv_cheats 1; bot_kick; mp_warmup_end; mp_freezetime 0; mp_roundtime_defuse 60; mp_buy_anywhere 1; mp_maxmoney 60000; mp_startmoney 60000; sv_infinite_ammo 1; ammo_grenade_limit_total 5; sv_grenade_trajectory_prac_pipreview 1; mp_restartgame 1`
2. `give weapon_smokegrenade` (or the lineup's grenade).
3. Paste the lineup's command, for example `setpos 1296.00 -352.00 -167.97;setang -42.41 -173.95 0`.
4. Throw it with the technique shown (e.g. "Jump throw"). For jump throws, setpos puts you on the take-off spot.
5. If it lands where the pro's did, take the standing, aim and landing screenshots, attach them, and press
   **I verified it in-game**. If not, mark it Outdated or fix it in the editor.

## Command line

The same parser runs without the app, useful for checking a batch of demos:

```
cd src-tauri
cargo run --release --example parse_demo -- --url https://www.hltv.org/matches/2394170 \
  --report report.md --pack ./pack match.dem
```

`--pack` writes a lineup pack the app can import from **Updates → Import a lineup pack**.

## Real-demo check

The **Real demo check** GitHub workflow (manual and weekly) downloads a public B8 vs Vitality Mirage demo
(HLTV match 2394170, published as a test file by the awpy project), parses it on Windows and uploads the report
and pack. Result on 2026-12-16: 18 rounds, 315 grenades, 10 T spawns and 5 CT spawns, 123 candidate lineups,
16 instant spawn throws (window smokes from four different T spawns, catwalk smokes), parsed in about 10 s.

## Limits

- Angles in a demo are what the server recorded. They are usually within a fraction of a degree of the real
  lineup, which is why every candidate has to be checked in-game before it counts as verified.
- The demo can't tell a jump-throw bind from a manual jump throw, or whether the player used a crosshair
  reference. That's what your screenshots add.
- Spawn numbering is SmokeLab's own (north to south, then west to east, in the order spawns were first seen).

## Built-in starter matches

So the app isn't empty on first launch, it ships three pro matches already parsed with this same parser
(`src-tauri/starter/`, loaded once on first launch; **Pro Lineups → Load the built-in pro matches** brings them
back if removed). The demo files are public test files from the awpy project. Event and date were checked
against public match pages on 2026-12-16 (dates in UTC):

| Map | Match | Event | Date | Source |
|---|---|---|---|---|
| Mirage | B8 vs Team Vitality (5-13) | IEM Atlanta 2026 | 2026-05-13 | https://www.hltv.org/matches/2394170 |
| Inferno | 9z vs PARIVISION (13-10), grand final | XSE Pro League 2026 | 2026-07-12 | https://www.hltv.org/matches/2395492 |
| Nuke | RED Canids vs 9z (13-11) | BetBoom RUSH B! Summit 2026: Part Deux | 2026-02-28 | https://www.hltv.org/stats/matches/mapstatsid/221001/9z-vs-red-canids |

The Nuke match server didn't set team names, so those throws have no team. Throws by bots (standing in for a
disconnected player) are skipped. Everything is "Seen in pro demo"; none of it counts as verified.
