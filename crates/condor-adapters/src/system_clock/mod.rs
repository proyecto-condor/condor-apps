pub mod fake;

use std::time::{SystemTime, UNIX_EPOCH};

use condor_engine::Clock;

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    /// A clock set before 1970 reads as 0 rather than failing a DNS answer.
    fn unix_seconds(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_time_after_2023() {
        assert!(SystemClock.unix_seconds() > 1_700_000_000);
    }
}
