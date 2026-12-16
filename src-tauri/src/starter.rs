//! Built-in starter data: real pro demos, already parsed with SmokeLab's own
//! parser (`examples/parse_demo.rs --json`), so the app isn't empty on first
//! launch. The demo files are public test files from the awpy project
//! (github.com/pnxenopoulos/awpy-fixtures). Everything they produce has status
//! "Seen in pro demo". Event, date and URL were checked against public match
//! pages on 2026-12-16 (dates in UTC).
use crate::db::{demos::PARSER_VERSION, Db};
use crate::demo::DemoAnalysis;
use crate::error::{AppError, AppResult};
use crate::models::{DemoImportResult, DemoMeta};

pub struct StarterDemo {
    pub json: &'static str,
    pub tournament: &'static str,
    pub match_date: &'static str,
    pub source_url: &'static str,
}

pub const DEMOS: &[StarterDemo] = &[
    StarterDemo {
        // B8 vs Team Vitality, Mirage 5-13
        json: include_str!("../starter/mirage-2394170.json"),
        tournament: "IEM Atlanta 2026",
        match_date: "2026-05-13",
        source_url: "https://www.hltv.org/matches/2394170",
    },
    StarterDemo {
        // 9z vs PARIVISION, grand final, Inferno 13-10
        json: include_str!("../starter/inferno-2395492.json"),
        tournament: "XSE Pro League 2026",
        match_date: "2026-07-12",
        source_url: "https://www.hltv.org/matches/2395492/9z-vs-parivision-xse-pro-league-guangzhou-2026",
    },
    StarterDemo {
        // RED Canids vs 9z, Nuke 13-11. The server didn't set team names.
        json: include_str!("../starter/nuke-221001.json"),
        tournament: "BetBoom RUSH B! Summit 2026: Part Deux",
        match_date: "2026-02-28",
        source_url: "https://www.hltv.org/stats/matches/mapstatsid/221001/9z-vs-red-canids",
    },
];

const DONE_KEY: &str = "starter_pack_v1";

impl Db {
    /// Import the built-in demos. Safe to call again: already imported demos
    /// (same SHA-256) are skipped.
    pub fn import_starter(&self) -> AppResult<Vec<DemoImportResult>> {
        let mut out = vec![];
        for d in DEMOS {
            let a: DemoAnalysis = serde_json::from_str(d.json).map_err(|e| AppError::invalid(format!("starter data: {e}")))?;
            let meta = DemoMeta {
                tournament: Some(d.tournament.into()),
                match_date: Some(d.match_date.into()),
                source_url: Some(d.source_url.into()),
            };
            out.push(self.import_demo(&a, &meta)?);
        }
        self.set_setting_raw(DONE_KEY, "true")?;
        Ok(out)
    }

    /// On first launch only. If the person later removes the starter demos,
    /// they don't come back by themselves.
    /// Starter demos that are still there but were read by an older parser
    /// are replaced with the current data.
    pub fn import_starter_once(&self) -> AppResult<()> {
        if self.get_setting_raw(DONE_KEY)?.is_none() {
            self.import_starter()?;
            return Ok(());
        }
        for d in DEMOS {
            let a: DemoAnalysis = serde_json::from_str(d.json).map_err(|e| AppError::invalid(format!("starter data: {e}")))?;
            if matches!(self.stored_import(&a.sha256)?, Some((_, v, _)) if v < PARSER_VERSION) {
                self.import_demo(&a, &DemoMeta::default())?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::db::test_db;
    use crate::models::LineupFilter;

    #[test]
    fn starter_data_loads_once_and_is_never_verified() {
        let (db, _d) = test_db();
        db.import_starter_once().unwrap();
        let demos = db.list_demo_imports().unwrap();
        assert_eq!(demos.len(), 3);
        assert!(demos.iter().all(|d| d.tournament.is_some() && d.match_date.is_some() && d.source_url.is_some()));
        let all = db.list_lineups(&LineupFilter::default()).unwrap();
        assert!(all.len() > 300);
        assert!(all.iter().all(|l| l.status == "observed" && l.origin == "pro_demo"));
        for m in ["mirage", "inferno", "nuke"] {
            assert!(!db.list_spawns(m, Some("T")).unwrap().is_empty(), "{m} T spawns");
            assert!(!db.list_spawns(m, Some("CT")).unwrap().is_empty(), "{m} CT spawns");
        }
        // Removing a starter demo: not re-added on the next launch.
        db.delete_demo_import(demos[0].id).unwrap();
        db.import_starter_once().unwrap();
        assert_eq!(db.list_demo_imports().unwrap().len(), 2);
        // The button brings it back.
        let r = db.import_starter().unwrap();
        assert_eq!(r.iter().filter(|x| x.already_imported).count(), 2);
        assert_eq!(db.list_demo_imports().unwrap().len(), 3);
    }
}
