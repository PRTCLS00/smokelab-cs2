//! Runs the parser on a real pro demo when SMOKELAB_TEST_DEMO points to one
//! (the "Real demo check" workflow downloads a public B8 vs Vitality Mirage
//! demo for this). Skipped otherwise, so normal test runs stay fast.
use smokelab_lib::db::Db;
use smokelab_lib::demo;
use smokelab_lib::models::{DemoMeta, LineupFilter};

#[test]
fn parses_a_real_mirage_demo() {
    let Ok(path) = std::env::var("SMOKELAB_TEST_DEMO") else {
        eprintln!("SMOKELAB_TEST_DEMO not set, skipping");
        return;
    };
    let a = demo::analyze(std::path::Path::new(&path)).expect("parse demo");
    assert_eq!(a.map_name, "de_mirage");
    assert_eq!(a.teams.len(), 2, "both team names come from the demo");
    assert!(a.rounds.len() >= 13, "a full match has at least 13 rounds");
    assert!(a.throws.len() > 100, "pro matches have hundreds of grenades");
    assert!(a.spawns.iter().any(|s| s.side == "T") && a.spawns.iter().any(|s| s.side == "CT"));
    let with_landing = a.throws.iter().filter(|t| t.land.is_some()).count();
    assert!(with_landing * 100 / a.throws.len() >= 95, "almost every throw has a landing point");

    let db = Db::open_in_memory(std::env::temp_dir().join("smokelab-real-demo")).unwrap();
    let r = db.import_demo(&a, &DemoMeta::default()).unwrap();
    assert!(r.lineups_created > 0);
    let grid = db.instant_grid("mirage", "T").unwrap();
    assert!(!grid.spawns.is_empty());
    let all = db.list_lineups(&LineupFilter { map_id: Some("mirage".into()), ..Default::default() }).unwrap();
    assert!(all.iter().all(|l| l.status == "observed" && l.origin == "pro_demo"));
    for l in all.iter().take(20) {
        let d = db.get_lineup(l.id).unwrap();
        assert!(d.setpos.as_deref().unwrap().starts_with("setpos "));
        assert!(d.setang.as_deref().unwrap().starts_with("setang "));
        assert!(!d.observations.is_empty());
    }
}
