use std::collections::VecDeque;

use crate::Domain;

const SECONDS_PER_DAY: i64 = 86_400;
/// The screen lists today's blocks; more than this in one day is not a list anyone reads.
const CAPACITY: usize = 50;
/// A browser asks for one name several times over (A, AAAA, retries): that is one block.
const SAME_VISIT_SECONDS: i64 = 60;

/// The sites blocked during the current local day, newest last, for the person to see on
/// their own phone. Only listed (blocked) names, never an allowed one; kept in memory and
/// forgotten at local midnight.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecentBlocks {
    day: i64,
    blocks: VecDeque<(Domain, i64)>,
}

impl RecentBlocks {
    /// False if this block belongs to a visit already recorded.
    pub fn record(&mut self, name: Domain, local_seconds: i64) -> bool {
        self.roll(local_seconds);
        let repeated = self.blocks.iter().any(|(known, at)| {
            known == &name && local_seconds.saturating_sub(*at) < SAME_VISIT_SECONDS
        });
        if repeated {
            return false;
        }
        self.blocks.push_back((name, local_seconds));
        while self.blocks.len() > CAPACITY {
            self.blocks.pop_front();
        }
        true
    }

    /// Today's, newest first, with their local time.
    pub fn today(&self, local_seconds: i64) -> impl Iterator<Item = &(Domain, i64)> {
        let today = local_seconds.div_euclid(SECONDS_PER_DAY) == self.day;
        self.blocks.iter().rev().filter(move |_| today)
    }

    fn roll(&mut self, local_seconds: i64) {
        let day = local_seconds.div_euclid(SECONDS_PER_DAY);
        if day != self.day {
            self.day = day;
            self.blocks.clear();
        }
    }
}

/// `login.pagos-banco.test` → `login[.]pagos-banco[.]test`: shown to people, never a link.
pub fn defang(domain: &Domain) -> String {
    domain.as_str().replace('.', "[.]")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn domain(name: &str) -> Domain {
        Domain::parse(name).unwrap()
    }

    const NOON: i64 = 20_000 * SECONDS_PER_DAY + 43_200;

    #[test]
    fn lists_today_newest_first_and_forgets_at_midnight() {
        let mut recent = RecentBlocks::default();
        recent.record(domain("a.test"), NOON);
        recent.record(domain("b.test"), NOON + 60);
        let names: Vec<_> = recent.today(NOON + 120).map(|(d, _)| d.as_str()).collect();
        assert_eq!(names, ["b.test", "a.test"]);
        assert_eq!(recent.today(NOON + SECONDS_PER_DAY).count(), 0);
        recent.record(domain("c.test"), NOON + SECONDS_PER_DAY);
        assert_eq!(recent.today(NOON + SECONDS_PER_DAY).count(), 1);
    }

    #[test]
    fn counts_the_repeated_queries_of_one_visit_once() {
        let mut recent = RecentBlocks::default();
        assert!(recent.record(domain("a.test"), NOON));
        assert!(!recent.record(domain("a.test"), NOON + 59));
        assert!(recent.record(domain("b.test"), NOON + 59));
        assert!(recent.record(domain("a.test"), NOON + 60));
        assert_eq!(recent.today(NOON + 60).count(), 3);
    }

    #[test]
    fn is_bounded() {
        let mut recent = RecentBlocks::default();
        for i in 0..CAPACITY + 3 {
            recent.record(domain(&format!("s{i}.test")), NOON);
        }
        assert_eq!(recent.today(NOON).count(), CAPACITY);
    }

    #[test]
    fn defangs_every_dot() {
        assert_eq!(
            defang(&domain("login.pagos-banco.test")),
            "login[.]pagos-banco[.]test"
        );
    }
}
