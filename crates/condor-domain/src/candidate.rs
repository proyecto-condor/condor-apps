use crate::Domain;
use crate::hour::start_of_hour;

/// How old a candidate may be when it is sent: `condor-backend` refuses a whole batch with an
/// hour more than 7 days before the current one, so one hour of margin is left.
const MAX_AGE_SECONDS: u64 = 7 * 24 * 3_600 - 3_600;

/// Where a candidate came from. Each source has its own opt-in and its own queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CandidateSource {
    /// A rare domain the phone resolved.
    Browsing,
    /// A link in a message from an unknown sender. Nothing produces it yet: iOS does not let
    /// the message filter write anywhere the app can read (ADR 0010).
    Sms,
}

/// A domain sent for review, only with the person's opt-in (ADR 0010). Never a device ID, an
/// IP, a sender or a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub domain: Domain,
    /// The normalized link, for [`CandidateSource::Sms`] only.
    pub url: Option<String>,
    /// Unix time in seconds, truncated to the start of its hour.
    pub hour: u64,
}

impl Candidate {
    pub fn new(domain: Domain, url: Option<String>, unix_seconds: u64) -> Self {
        Self {
            domain,
            url,
            hour: start_of_hour(unix_seconds),
        }
    }

    /// Too old to be accepted at `now`: sending it would get its whole batch refused.
    pub fn is_stale(&self, now: u64) -> bool {
        start_of_hour(now).saturating_sub(self.hour) > MAX_AGE_SECONDS
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn is_stale_after_almost_seven_days() {
        let candidate = Candidate::new(Domain::parse("a.test").unwrap(), None, 3_600 * 1_000);
        let hour = |hours: u64| 3_600 * (1_000 + hours);
        assert!(!candidate.is_stale(hour(0)));
        assert!(!candidate.is_stale(hour(6 * 24 + 23)));
        assert!(candidate.is_stale(hour(6 * 24 + 23) + 3_600));
    }
}
