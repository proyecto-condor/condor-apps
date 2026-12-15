use crate::Domain;

/// The same site is announced at most once in this window.
const PER_SITE_SECONDS: u64 = 10 * 60;
/// Bursts are coalesced: at most one notification in this window, the latest site wins.
const ANY_SECONDS: u64 = 30;
/// Sites remembered for the per-site window.
const REMEMBERED: usize = 32;

/// Decides when a block becomes a notification on the phone: once per site per ten minutes,
/// and at most one every thirty seconds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BlockNotices {
    pending: Option<Domain>,
    announced: Vec<(Domain, u64)>,
    last: Option<u64>,
}

impl BlockNotices {
    pub fn record(&mut self, site: &Domain, now: u64) {
        let recent = self
            .announced
            .iter()
            .any(|(known, at)| known == site && now.saturating_sub(*at) < PER_SITE_SECONDS);
        if !recent {
            self.pending = Some(site.clone());
        }
    }

    /// The site to announce now, if any.
    pub fn take(&mut self, now: u64) -> Option<Domain> {
        if self
            .last
            .is_some_and(|last| now.saturating_sub(last) < ANY_SECONDS)
        {
            return None;
        }
        let site = self.pending.take()?;
        self.last = Some(now);
        self.announced.retain(|(known, _)| known != &site);
        self.announced.push((site.clone(), now));
        if self.announced.len() > REMEMBERED {
            self.announced.remove(0);
        }
        Some(site)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn domain(name: &str) -> Domain {
        Domain::parse(name).unwrap()
    }

    #[test]
    fn announces_a_site_once_per_ten_minutes() {
        let mut notices = BlockNotices::default();
        notices.record(&domain("a.test"), 0);
        assert_eq!(notices.take(0), Some(domain("a.test")));
        notices.record(&domain("a.test"), 60);
        assert_eq!(notices.take(60), None);
        notices.record(&domain("a.test"), 600);
        assert_eq!(notices.take(600), Some(domain("a.test")));
    }

    #[test]
    fn coalesces_a_burst_into_the_latest_site() {
        let mut notices = BlockNotices::default();
        notices.record(&domain("a.test"), 0);
        assert!(notices.take(0).is_some());
        notices.record(&domain("b.test"), 5);
        notices.record(&domain("c.test"), 6);
        assert_eq!(notices.take(10), None, "too soon after the last one");
        assert_eq!(notices.take(30), Some(domain("c.test")));
        assert_eq!(notices.take(90), None);
    }
}
