use crate::DomainHash;
use crate::hour::start_of_hour;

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
            hour: start_of_hour(unix_seconds),
        }
    }
}
