//! Learning: progress, attempts, spaced repetition, mastery, exam picks.
use super::{now, Db};
use crate::error::{AppError, AppResult};
use crate::models::*;
use crate::srs::{self, SrsState};
use rusqlite::{params, OptionalExtension};

impl Db {
    pub fn get_progress(&self, lineup_id: i64) -> AppResult<Progress> {
        let c = self.conn();
        let p = c
            .query_row(
                "SELECT level, success_count, fail_count, repetitions, ease_factor, interval_days, due_at, last_practiced_at
                 FROM progress WHERE lineup_id=?1",
                [lineup_id],
                |r| {
                    Ok(Progress {
                        level: r.get(0)?,
                        success_count: r.get(1)?,
                        fail_count: r.get(2)?,
                        repetitions: r.get(3)?,
                        ease_factor: r.get(4)?,
                        interval_days: r.get(5)?,
                        due_at: r.get(6)?,
                        last_practiced_at: r.get(7)?,
                    })
                },
            )
            .optional()?;
        Ok(p.unwrap_or(Progress { level: "unlearned".into(), ease_factor: 2.5, ..Default::default() }))
    }

    /// Record one in-game attempt (success/fail) and reschedule the lineup.
    pub fn record_attempt(&self, lineup_id: i64, success: bool, mode: &str) -> AppResult<Progress> {
        check_enum("mode", mode, &["reference", "memory", "exam", "free"])?;
        let cur = self.get_progress(lineup_id)?;
        let state = SrsState {
            repetitions: cur.repetitions,
            ease_factor: cur.ease_factor,
            interval_days: cur.interval_days,
            success_count: cur.success_count,
            fail_count: cur.fail_count,
        };
        let now_dt = chrono::Utc::now();
        let (s, due) = srs::review(&state, success, now_dt);
        let level = srs::level(&s);
        let ts = now();
        let due = due.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        let c = self.conn();
        let exists: i64 = c.query_row("SELECT count(*) FROM lineups WHERE id=?1", [lineup_id], |r| r.get(0))?;
        if exists == 0 {
            return Err(AppError::NotFound(format!("lineup {lineup_id}")));
        }
        let tx = c.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO attempts (lineup_id, success, mode, at) VALUES (?1, ?2, ?3, ?4)",
            params![lineup_id, success as i64, mode, ts],
        )?;
        tx.execute(
            "INSERT INTO progress (lineup_id, level, success_count, fail_count, repetitions, ease_factor, interval_days, due_at, last_practiced_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)
             ON CONFLICT(lineup_id) DO UPDATE SET level=excluded.level, success_count=excluded.success_count,
               fail_count=excluded.fail_count, repetitions=excluded.repetitions, ease_factor=excluded.ease_factor,
               interval_days=excluded.interval_days, due_at=excluded.due_at, last_practiced_at=excluded.last_practiced_at",
            params![lineup_id, level, s.success_count, s.fail_count, s.repetitions, s.ease_factor, s.interval_days, due, ts],
        )?;
        tx.commit()?;
        drop(c);
        self.get_progress(lineup_id)
    }

    /// Manually set a level (e.g. "I already know this one").
    pub fn set_level(&self, lineup_id: i64, level: &str) -> AppResult<()> {
        check_enum("level", level, &["unlearned", "learning", "practicing", "mastered"])?;
        self.conn().execute(
            "INSERT INTO progress (lineup_id, level) VALUES (?1, ?2)
             ON CONFLICT(lineup_id) DO UPDATE SET level=excluded.level",
            params![lineup_id, level],
        )?;
        Ok(())
    }

    pub fn training_overview(&self) -> AppResult<TrainingOverview> {
        let maps = {
            let c = self.conn();
            let mut st = c.prepare(
                "SELECT m.id, m.name, count(l.id),
                        sum(CASE WHEN COALESCE(p.level,'unlearned')='unlearned' THEN 1 ELSE 0 END),
                        sum(CASE WHEN p.level='learning' THEN 1 ELSE 0 END),
                        sum(CASE WHEN p.level='practicing' THEN 1 ELSE 0 END),
                        sum(CASE WHEN p.level='mastered' THEN 1 ELSE 0 END)
                 FROM maps m
                 LEFT JOIN lineups l ON l.map_id = m.id AND l.status <> 'outdated'
                 LEFT JOIN progress p ON p.lineup_id = l.id
                 GROUP BY m.id ORDER BY m.sort_order",
            )?;
            let v = st
                .query_map([], |r| {
                    let total: i64 = r.get(2)?;
                    let mastered: i64 = r.get::<_, Option<i64>>(6)?.unwrap_or(0);
                    Ok(MapMastery {
                        map_id: r.get(0)?,
                        name: r.get(1)?,
                        total,
                        unlearned: r.get::<_, Option<i64>>(3)?.unwrap_or(0),
                        learning: r.get::<_, Option<i64>>(4)?.unwrap_or(0),
                        practicing: r.get::<_, Option<i64>>(5)?.unwrap_or(0),
                        mastered,
                        mastery_percent: if total > 0 { mastered as f64 * 100.0 / total as f64 } else { 0.0 },
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            v
        };
        let due_ids = self.ids("SELECT lineup_id FROM progress WHERE due_at IS NOT NULL AND due_at <= ?1 ORDER BY due_at LIMIT 50", Some(now()))?;
        let recent_ids = self.ids(
            "SELECT lineup_id FROM progress WHERE last_practiced_at IS NOT NULL ORDER BY last_practiced_at DESC LIMIT 12",
            None,
        )?;
        let due = due_ids.into_iter().filter_map(|id| self.get_summary(id).ok()).collect();
        let recent = recent_ids.into_iter().filter_map(|id| self.get_summary(id).ok()).collect();
        let (total, ok): (i64, Option<i64>) =
            self.conn().query_row("SELECT count(*), sum(success) FROM attempts", [], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(TrainingOverview {
            maps,
            due,
            recent,
            total_attempts: total,
            success_rate: (total > 0).then(|| ok.unwrap_or(0) as f64 / total as f64),
        })
    }

    fn ids(&self, sql: &str, p: Option<String>) -> AppResult<Vec<i64>> {
        let c = self.conn();
        let mut st = c.prepare(sql)?;
        let v = match p {
            Some(p) => st.query_map([p], |r| r.get(0))?.collect::<Result<_, _>>()?,
            None => st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?,
        };
        Ok(v)
    }

    /// Exam mode: pick a random lineup, preferring due and unmastered ones.
    pub fn exam_pick(&self, map_id: Option<&str>, exclude_id: Option<i64>) -> AppResult<Option<LineupSummary>> {
        let id: Option<i64> = self
            .conn()
            .query_row(
                "SELECT l.id FROM lineups l LEFT JOIN progress p ON p.lineup_id = l.id
                 WHERE l.status IN ('verified','recreated','needs_revalidation')
                   AND (?1 IS NULL OR l.map_id = ?1) AND (?2 IS NULL OR l.id <> ?2)
                 ORDER BY (CASE WHEN p.due_at IS NOT NULL AND p.due_at <= ?3 THEN 0
                                WHEN COALESCE(p.level,'unlearned') <> 'mastered' THEN 1 ELSE 2 END),
                          random()
                 LIMIT 1",
                params![map_id, exclude_id, now()],
                |r| r.get(0),
            )
            .optional()?;
        id.map(|id| self.get_summary(id)).transpose()
    }

    pub fn dashboard_stats(&self) -> AppResult<DashboardStats> {
        let last_update = self.update_history(1)?.into_iter().next();
        let c = self.conn();
        let q = |sql: &str| -> rusqlite::Result<i64> { c.query_row(sql, [], |r| r.get(0)) };
        let due_now: i64 = c.query_row(
            "SELECT count(*) FROM progress WHERE due_at IS NOT NULL AND due_at <= ?1",
            [now()],
            |r| r.get(0),
        )?;
        Ok(DashboardStats {
            maps: q("SELECT count(*) FROM maps")?,
            lineups: q("SELECT count(*) FROM lineups")?,
            verified: q("SELECT count(*) FROM lineups WHERE status='verified'")?,
            observed: q("SELECT count(*) FROM lineups WHERE status='observed'")?,
            pro_observations: q("SELECT count(*) FROM pro_observations")?,
            favorites: q("SELECT count(*) FROM favorites")?,
            mastered: q("SELECT count(*) FROM progress WHERE level='mastered'")?,
            due_now,
            last_update,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::db::test_db;
    use crate::models::*;

    fn make(db: &crate::db::Db) -> i64 {
        let input = LineupInput {
            map_id: "nuke".into(), side: "CT".into(), grenade: "smoke".into(), title: "TEST".into(),
            ..Default::default()
        };
        db.upsert_lineup(&input, "user", "recreated").unwrap()
    }

    #[test]
    fn attempts_update_progress_and_overview() {
        let (db, _d) = test_db();
        let id = make(&db);
        let p = db.record_attempt(id, true, "free").unwrap();
        assert_eq!(p.level, "learning");
        assert_eq!(p.success_count, 1);
        let p = db.record_attempt(id, false, "exam").unwrap();
        assert_eq!(p.fail_count, 1);
        let ov = db.training_overview().unwrap();
        assert_eq!(ov.total_attempts, 2);
        assert_eq!(ov.success_rate, Some(0.5));
        let nuke = ov.maps.iter().find(|m| m.map_id == "nuke").unwrap();
        assert_eq!(nuke.total, 1);
        assert_eq!(nuke.learning, 1);
        assert_eq!(ov.recent.len(), 1);
        assert!(db.record_attempt(9999, true, "free").is_err());
        assert!(db.record_attempt(id, true, "bogus").is_err());
    }

    #[test]
    fn exam_pick_respects_map_and_exclusion() {
        let (db, _d) = test_db();
        let id = make(&db);
        assert_eq!(db.exam_pick(Some("nuke"), None).unwrap().map(|l| l.id), Some(id));
        assert!(db.exam_pick(Some("nuke"), Some(id)).unwrap().is_none());
        assert!(db.exam_pick(Some("ancient"), None).unwrap().is_none());
    }

    #[test]
    fn dashboard_counts_start_at_zero() {
        let (db, _d) = test_db();
        let s = db.dashboard_stats().unwrap();
        assert_eq!((s.maps, s.lineups, s.verified, s.pro_observations), (10, 0, 0, 0));
    }
}
