use condor_domain::{BlockSignal, DomainHash};

use crate::SignalBuffer;

pub trait Clock {
    fn unix_seconds(&self) -> u64;
}

/// `listed` is the entry reported by [`crate::Verdict::Block`], never the name the user asked for.
pub fn record_block(buffer: &mut SignalBuffer, clock: &impl Clock, listed: DomainHash) {
    buffer.push(BlockSignal::new(listed, clock.unix_seconds()));
}
