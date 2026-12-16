//! Spaced repetition (SM-2 variant) and progression levels.
//!
//! A successful in-game reproduction counts as quality 5, a failed one as quality 1.

use chrono::{DateTime, Duration, Utc};

#[derive(Debug, Clone, PartialEq)]
pub struct SrsState {
    pub repetitions: i64,
    pub ease_factor: f64,
    pub interval_days: f64,
    pub success_count: i64,
    pub fail_count: i64,
}

impl Default for SrsState {
    fn default() -> Self {
        SrsState { repetitions: 0, ease_factor: 2.5, interval_days: 0.0, success_count: 0, fail_count: 0 }
    }
}

/// Apply one attempt. Returns the new state and the next due time.
pub fn review(state: &SrsState, success: bool, now: DateTime<Utc>) -> (SrsState, DateTime<Utc>) {
    let mut s = state.clone();
    let q: f64 = if success { 5.0 } else { 1.0 };
    if success {
        s.success_count += 1;
        s.repetitions += 1;
        s.interval_days = match s.repetitions {
            1 => 1.0,
            2 => 3.0,
            _ => (s.interval_days.max(1.0) * s.ease_factor).round(),
        };
    } else {
        s.fail_count += 1;
        s.repetitions = 0;
        // Failed lineups come back in the same session (10 minutes).
        s.interval_days = 10.0 / (24.0 * 60.0);
    }
    s.ease_factor = (s.ease_factor + (0.1 - (5.0 - q) * (0.08 + (5.0 - q) * 0.02))).max(1.3);
    let due = now + Duration::seconds((s.interval_days * 86_400.0) as i64);
    (s, due)
}

/// Progression level from the SRS state.
/// * unlearned  - never attempted
/// * learning   - attempted, fewer than 2 consecutive successes
/// * practicing - 2+ consecutive successes
/// * mastered   - 4+ consecutive successes and an interval of at least 14 days
pub fn level(s: &SrsState) -> &'static str {
    if s.success_count + s.fail_count == 0 {
        "unlearned"
    } else if s.repetitions >= 4 && s.interval_days >= 14.0 {
        "mastered"
    } else if s.repetitions >= 2 {
        "practicing"
    } else {
        "learning"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_lineup_is_unlearned() {
        assert_eq!(level(&SrsState::default()), "unlearned");
    }

    #[test]
    fn successes_progress_to_mastered() {
        let now = Utc::now();
        let mut s = SrsState::default();
        let mut levels = vec![];
        for _ in 0..5 {
            s = review(&s, true, now).0;
            levels.push(level(&s));
        }
        assert_eq!(levels, vec!["learning", "practicing", "practicing", "mastered", "mastered"]);
        assert!(s.interval_days >= 14.0);
    }

    #[test]
    fn failure_resets_and_lowers_ease() {
        let now = Utc::now();
        let mut s = SrsState::default();
        for _ in 0..4 {
            s = review(&s, true, now).0;
        }
        let before = s.ease_factor;
        let (s2, due) = review(&s, false, now);
        assert_eq!(s2.repetitions, 0);
        assert_eq!(level(&s2), "learning");
        assert!(s2.ease_factor < before);
        assert!(due - now <= Duration::minutes(11));
    }

    #[test]
    fn ease_never_below_floor() {
        let now = Utc::now();
        let mut s = SrsState::default();
        for _ in 0..20 {
            s = review(&s, false, now).0;
        }
        assert!((s.ease_factor - 1.3).abs() < 1e-9);
    }
}
