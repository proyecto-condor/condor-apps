use condor_engine::{BlockSignal, SignalSink, SinkError};

/// A sink that is always offline, to prove signals wait and nothing breaks.
#[derive(Debug, Clone, Copy, Default)]
pub struct OfflineSignalSink;

impl SignalSink for OfflineSignalSink {
    fn send(&mut self, _signals: &[BlockSignal]) -> Result<(), SinkError> {
        Err(SinkError::Unavailable)
    }
}
