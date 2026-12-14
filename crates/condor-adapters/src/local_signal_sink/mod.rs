pub mod fake;

use condor_engine::{BlockSignal, SignalSink, SinkError};

/// Keeps delivered signals on the device and sends nothing: `condor-backend` has no signals
/// endpoint yet. Only the count is kept, which is all a test or a tester needs.
#[derive(Debug, Clone, Copy, Default)]
pub struct LocalSignalSink {
    kept: u64,
}

impl LocalSignalSink {
    pub fn kept(&self) -> u64 {
        self.kept
    }
}

impl SignalSink for LocalSignalSink {
    fn send(&mut self, signals: &[BlockSignal]) -> Result<(), SinkError> {
        self.kept = self.kept.saturating_add(signals.len() as u64);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use condor_engine::DomainHash;

    use super::*;

    #[test]
    fn counts_every_signal_it_keeps() {
        let mut sink = LocalSignalSink::default();
        let signal = BlockSignal::new(DomainHash(1), 0);
        assert_eq!(sink.send(&[signal, signal]), Ok(()));
        assert_eq!(sink.send(&[signal]), Ok(()));
        assert_eq!(sink.kept(), 3);
    }
}
