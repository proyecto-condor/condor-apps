use condor_domain::BlockSignal;
use thiserror::Error;

use crate::SignalBuffer;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SinkError {
    #[error("the signals could not be delivered")]
    Unavailable,
}

pub trait SignalSink {
    fn send(&mut self, signals: &[BlockSignal]) -> Result<(), SinkError>;
}

/// Sends everything waiting in one batch. On failure the signals stay for the next call.
pub fn flush_signals(
    buffer: &mut SignalBuffer,
    sink: &mut impl SignalSink,
) -> Result<(), SinkError> {
    if buffer.is_empty() {
        return Ok(());
    }
    sink.send(buffer.pending())?;
    buffer.clear();
    Ok(())
}
