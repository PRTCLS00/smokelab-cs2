//! Database coverage report: how many verified lineups exist per map,
//! destination and spawn, and which spawns have no verified instant smoke.
use super::Db;
use crate::error::AppResult;
use crate::models::*;
use rusqlite::params;

impl Db {
    pub fn coverage(&self) -> AppResult<Vec<MapCoverage>> {
        let maps = self.list_maps()?;
        let mut out = vec![];
        for m in maps {
            let c = self.conn();
            let count = |sql: &str| -> rusqlite::Result<i64> { c.query_row(sql, params![m.id], |r| r.get(0)) };
            let t_spawns = count("SELECT count(*) FROM spawns WHERE map_id=?1 AND side='T'")?;
            let ct_spawns = count("SELECT count(*) FROM spawns WHERE map_id=?1 AND side='CT'")?;
            let lineups_total = count("SELECT count(*) FROM lineups WHERE map_id=?1")?;
            let st = |s: &str| -> rusqlite::Result<i64> {
                c.query_row("SELECT count(*) FROM lineups WHERE map_id=?1 AND status=?2", params![m.id, s], |r| r.get(0))
            };
            let (observed, recreated, verified, needs_revalidation, outdated) =
                (st("observed")?, st("recreated")?, st("verified")?, st("needs_revalidation")?, st("outdated")?);
            let pro_observations = count("SELECT count(*) FROM pro_observations WHERE map_id=?1")?;
            let demos_parsed = count("SELECT count(*) FROM demo_imports WHERE map_id=?1")?;
            let with_screenshots = count(
                "SELECT count(*) FROM lineups l WHERE l.map_id=?1 AND EXISTS (SELECT 1 FROM media x WHERE x.lineup_id=l.id AND x.kind='aim')",
            )?;

            let mut q = c.prepare(
                "SELECT s.side, s.spawn_number FROM spawns s WHERE s.map_id=?1 AND s.side='T' AND NOT EXISTS (
                   SELECT 1 FROM lineups l WHERE l.spawn_id=s.id AND l.is_instant=1 AND l.grenade='smoke' AND l.status='verified')
                 UNION ALL
                 SELECT s.side, s.spawn_number FROM spawns s WHERE s.map_id=?1 AND s.side='CT' AND NOT EXISTS (
                   SELECT 1 FROM lineups l WHERE l.spawn_id=s.id AND l.is_instant=1 AND l.grenade='smoke' AND l.status='verified')",
            )?;
            let spawns_without_verified_instant = q
                .query_map([&m.id], |r| Ok(SpawnRef { side: r.get(0)?, spawn_number: r.get(1)? }))?
                .collect::<Result<Vec<_>, _>>()?;

            let mut q = c.prepare(
                "SELECT d.id, d.name, d.area,
                        sum(CASE WHEN l.status='verified' THEN 1 ELSE 0 END),
                        sum(CASE WHEN l.status='observed' THEN 1 ELSE 0 END),
                        count(l.id)
                 FROM destinations d LEFT JOIN lineups l ON l.destination_id = d.id
                 WHERE d.map_id=?1 GROUP BY d.id ORDER BY d.area, d.name",
            )?;
            let mut destinations = q
                .query_map([&m.id], |r| {
                    Ok(DestinationCoverage {
                        destination_id: r.get(0)?,
                        name: r.get(1)?,
                        area: r.get(2)?,
                        verified: r.get::<_, Option<i64>>(3)?.unwrap_or(0),
                        observed: r.get::<_, Option<i64>>(4)?.unwrap_or(0),
                        total: r.get(5)?,
                        instant_spawns_verified: vec![],
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            let mut q = c.prepare(
                "SELECT DISTINCT s.side, s.spawn_number FROM lineups l JOIN spawns s ON s.id=l.spawn_id
                 WHERE l.destination_id=?1 AND l.is_instant=1 AND l.status='verified' ORDER BY s.side DESC, s.spawn_number",
            )?;
            for d in destinations.iter_mut() {
                d.instant_spawns_verified = q
                    .query_map([d.destination_id], |r| Ok(SpawnRef { side: r.get(0)?, spawn_number: r.get(1)? }))?
                    .collect::<Result<Vec<_>, _>>()?;
            }
            out.push(MapCoverage {
                map_id: m.id.clone(),
                name: m.name.clone(),
                pool_status: m.pool_status.clone(),
                t_spawns,
                ct_spawns,
                lineups_total,
                observed,
                recreated,
                verified,
                needs_revalidation,
                outdated,
                pro_observations,
                demos_parsed,
                with_screenshots,
                spawns_without_verified_instant,
                destinations,
            });
        }
        Ok(out)
    }

    pub fn coverage_markdown(&self) -> AppResult<String> {
        let cov = self.coverage()?;
        let mut s = String::new();
        s.push_str("# SmokeLab CS2 - database coverage report\n\n");
        s.push_str(&format!("Generated: {}\n\n", super::now()));
        s.push_str("Counts come straight from the local database. Nothing is estimated.\n\n");
        s.push_str("| Map | Pool | T spawns | CT spawns | Lineups | Verified | Recreated | Observed (pro demo) | Needs revalidation | Pro demos parsed | Pro throws parsed | With aim screenshot |\n");
        s.push_str("|---|---|---|---|---|---|---|---|---|---|---|---|\n");
        for m in &cov {
            s.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
                m.name, m.pool_status, m.t_spawns, m.ct_spawns, m.lineups_total, m.verified, m.recreated,
                m.observed, m.needs_revalidation, m.demos_parsed, m.pro_observations, m.with_screenshots
            ));
        }
        for m in &cov {
            s.push_str(&format!("\n## {}\n\n", m.name));
            if m.t_spawns + m.ct_spawns == 0 {
                s.push_str("- No spawn positions recorded yet.\n");
            } else if m.spawns_without_verified_instant.is_empty() {
                s.push_str("- Every recorded spawn has at least one verified instant smoke.\n");
            } else {
                let list: Vec<String> = m
                    .spawns_without_verified_instant
                    .iter()
                    .map(|r| format!("{} {}", r.side, r.spawn_number))
                    .collect();
                s.push_str(&format!("- Spawns with no verified instant smoke: {}\n", list.join(", ")));
            }
            if m.destinations.is_empty() {
                s.push_str("- No destinations recorded yet.\n");
            }
            for d in &m.destinations {
                let spawns: Vec<String> =
                    d.instant_spawns_verified.iter().map(|r| format!("{} {}", r.side, r.spawn_number)).collect();
                s.push_str(&format!(
                    "- {}{}: {} verified, {} observed only, {} total; verified instant from spawns: {}\n",
                    d.name,
                    d.area.as_ref().map(|a| format!(" ({a})")).unwrap_or_default(),
                    d.verified,
                    d.observed,
                    d.total,
                    if spawns.is_empty() { "none".into() } else { spawns.join(", ") }
                ));
            }
        }
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use crate::db::test_db;
    use crate::models::*;

    #[test]
    fn empty_database_reports_zero_everywhere() {
        let (db, _d) = test_db();
        let cov = db.coverage().unwrap();
        assert_eq!(cov.len(), 10);
        assert!(cov.iter().all(|m| m.lineups_total == 0 && m.verified == 0));
        let md = db.coverage_markdown().unwrap();
        assert!(md.contains("| Ancient | active_duty | 0 | 0 | 0 |"));
    }

    #[test]
    fn spawn_without_verified_instant_is_reported() {
        let (db, _d) = test_db();
        let s1 = db.upsert_spawn(&SpawnInput { id: None, map_id: "inferno".into(), side: "T".into(), spawn_number: 1,
            label: None, pos_x: None, pos_y: None, pos_z: None, yaw: None }, "user").unwrap();
        db.upsert_spawn(&SpawnInput { id: None, map_id: "inferno".into(), side: "T".into(), spawn_number: 2,
            label: None, pos_x: None, pos_y: None, pos_z: None, yaw: None }, "user").unwrap();
        let d = db.upsert_destination(&DestinationInput { id: None, map_id: "inferno".into(), name: "TEST".into(),
            area: Some("B".into()), description: None }).unwrap();
        let id = db.upsert_lineup(&LineupInput { map_id: "inferno".into(), side: "T".into(), grenade: "smoke".into(),
            title: "TEST".into(), destination_id: Some(d), spawn_id: Some(s1), is_instant: true, ..Default::default() },
            "user", "recreated").unwrap();
        let inf = |db: &crate::db::Db| db.coverage().unwrap().into_iter().find(|m| m.map_id == "inferno").unwrap();
        assert_eq!(inf(&db).spawns_without_verified_instant.len(), 2, "recreated is not verified");
        db.set_lineup_status(id, "verified").unwrap();
        let c = inf(&db);
        assert_eq!(c.spawns_without_verified_instant.len(), 1);
        assert_eq!(c.spawns_without_verified_instant[0].spawn_number, 2);
        assert_eq!(c.destinations[0].instant_spawns_verified.len(), 1);
    }
}
