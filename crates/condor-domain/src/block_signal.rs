use crate::DomainHash;

const SECONDS_PER_HOUR: u64 = 3600;

/// All that leaves the device about a block: which list entry, and the hour (CO-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockSignal {
    pub hash: DomainHash,
    /// Unix time in seconds, truncated to the start of its hour.
    pub hour: u64,
}

impl BlockSignal {
    pub fn new(hash: DomainHash, unix_seconds: u64) -> Self {
        Self {
            hash,
            hour: unix_seconds - unix_seconds % SECONDS_PER_HOUR,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_hour() {
        for (seconds, hour) in [(0, 0), (3599, 0), (3600, 3600), (7265, 7200)] {
            assert_eq!(BlockSignal::new(DomainHash(1), seconds).hour, hour);
        }
    }
}
