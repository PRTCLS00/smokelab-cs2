//! Parse pro CS2 demos from the command line, the same way the app does.
//!
//! Usage:
//!   cargo run --release --example parse_demo -- [options] match.dem [more.dem ...]
//!
//! Options:
//!   --db <file>          store into this SmokeLab database (default: in memory)
//!   --tournament <name>  event name (a demo doesn't record it)
//!   --date <YYYY-MM-DD>  match date (a demo doesn't record it)
//!   --url <https://...>  source page, e.g. the HLTV match page
//!   --report <file.md>   write a Markdown report of candidate lineups
//!   --pack <dir>         export the result as a lineup pack the app can import
//!   --json <file>        write the raw analysis of the last demo as JSON
use smokelab_lib::db::Db;
use smokelab_lib::demo;
use smokelab_lib::models::{DemoMeta, LineupFilter};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() {
    let mut args = std::env::args().skip(1);
    let (mut db_path, mut report, mut pack, mut json) = (None, None, None, None);
    let mut meta = DemoMeta::default();
    let mut demos: Vec<PathBuf> = vec![];
    while let Some(a) = args.next() {
        let mut val = || args.next().unwrap_or_else(|| panic!("{a} needs a value"));
        match a.as_str() {
            "--db" => db_path = Some(PathBuf::from(val())),
            "--tournament" => meta.tournament = Some(val()),
            "--date" => meta.match_date = Some(val()),
            "--url" => meta.source_url = Some(val()),
            "--report" => report = Some(PathBuf::from(val())),
            "--pack" => pack = Some(PathBuf::from(val())),
            "--json" => json = Some(PathBuf::from(val())),
            _ => demos.push(PathBuf::from(a)),
        }
    }
    if demos.is_empty() {
        eprintln!("usage: parse_demo [--db file] [--tournament X] [--date YYYY-MM-DD] [--url URL] [--report out.md] [--pack dir] demo.dem...");
        std::process::exit(2);
    }
    let media = std::env::temp_dir().join("smokelab-parse-demo-media");
    let db = match &db_path {
        Some(p) => Db::open(p, media),
        None => Db::open_in_memory(media),
    }
    .expect("open database");

    let mut md = String::new();
    let mut maps = vec![];
    for path in &demos {
        let t = std::time::Instant::now();
        let a = demo::analyze(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let parse_time = t.elapsed();
        let r = db.import_demo(&a, &meta).expect("store demo");
        eprintln!(
            "{}: {} on {} - {} rounds, {} throws, {} candidate lineups ({} instant throws), {} spawns, parsed in {:.1}s",
            a.file_name, a.teams.join(" vs "), a.map_name, a.rounds.len(), a.throws.len(), r.lineups_created,
            r.instant_candidates, a.spawns.len(), parse_time.as_secs_f32()
        );
        for w in &r.warnings {
            eprintln!("  warning: {w}");
        }
        if let Some(j) = &json {
            std::fs::write(j, serde_json::to_string_pretty(&a).unwrap()).expect("write json");
        }
        let _ = writeln!(md, "## {}\n", a.file_name);
        let _ = writeln!(md, "- Map: `{}`  \n- Teams (from the demo): {}  \n- Server: {}  \n- CS2 build: {}  \n- SHA-256: `{}`  \n- Rounds: {}, grenade throws: {}  \n- Tournament / date / source: {} / {} / {}\n",
            a.map_name, a.teams.join(" vs "), a.server_name.as_deref().unwrap_or("?"),
            a.build_num.map(|b| b.to_string()).unwrap_or("?".into()), a.sha256, a.rounds.len(), a.throws.len(),
            meta.tournament.as_deref().unwrap_or("not given"), meta.match_date.as_deref().unwrap_or("not given"),
            meta.source_url.as_deref().unwrap_or("not given"));
        if let Some(id) = r.map_id {
            if !maps.contains(&id) {
                maps.push(id);
            }
        }
    }

    for map_id in &maps {
        let _ = writeln!(md, "## Spawns on {map_id}\n\n| Side | # | setpos | Player-rounds seen |\n|---|---|---|---|");
        for side in ["T", "CT"] {
            for s in db.list_spawns(map_id, Some(side)).unwrap() {
                let n: i64 = db.conn().query_row("SELECT demo_sightings FROM spawns WHERE id=?1", [s.id], |r| r.get(0)).unwrap();
                let _ = writeln!(md, "| {side} | {} | `setpos {:.0} {:.0} {:.2}` | {n} |", s.spawn_number,
                    s.pos_x.unwrap_or(0.0), s.pos_y.unwrap_or(0.0), s.pos_z.unwrap_or(0.0));
            }
        }
        let mut lineups = db.list_lineups(&LineupFilter { map_id: Some(map_id.clone()), ..Default::default() }).unwrap();
        lineups.sort_by(|a, b| {
            b.is_instant.cmp(&a.is_instant)
                .then(a.grenade.cmp(&b.grenade))
                .then(b.pro_observation_count.cmp(&a.pro_observation_count))
                .then(a.title.cmp(&b.title))
        });
        for (heading, instant) in [("Instant throws from a spawn spot", true), ("Other throws", false)] {
            let _ = writeln!(md, "\n## {heading} on {map_id}\n\n| Lineup | Side | Technique (from demo) | Pro throws | Thrown by | Console (paste in a private server) |\n|---|---|---|---|---|---|");
            for l in lineups.iter().filter(|l| l.is_instant == instant) {
                let d = db.get_lineup(l.id).unwrap();
                let mut who: Vec<String> = d.observations.iter().map(|o| format!("{} (R{})", o.player, o.round_number.unwrap_or(0))).collect();
                who.dedup();
                let _ = writeln!(md, "| {} | {} | {} | {} | {} | `{};{}` |", l.title, l.side,
                    l.throw_technique.as_deref().unwrap_or("not clear"), l.pro_observation_count, who.join(", "),
                    d.setpos.unwrap_or_default(), d.setang.unwrap_or_default());
            }
        }
        md.push('\n');
    }

    if let Some(p) = report {
        let head = "# SmokeLab CS2 - pro demo parse report\n\nEverything below was read from the demo files. Each row is a candidate lineup with status \"Seen in pro demo\": it is not verified until you recreate it in-game.\n\n";
        std::fs::write(&p, format!("{head}{md}")).expect("write report");
        eprintln!("report: {}", p.display());
    }
    if let Some(dir) = pack {
        let n = db.export_pack(Path::new(&dir), "Pro demo candidates", None, false).expect("export pack");
        eprintln!("pack: {} ({n} lineups)", dir.display());
    }
}
