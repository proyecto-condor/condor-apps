use condor_engine::{CandidateQueue, CandidateSink, CandidateSource, Clock, submit_candidates};

use crate::CoreError;

/// Sends the waiting candidates. Apart from the filter so a slow network never holds DNS.
pub(crate) struct Uploader<Q, K> {
    pub(crate) queue: Q,
    /// `None` when the build has no endpoint: candidates wait.
    pub(crate) sink: Option<K>,
    pub(crate) sent: u32,
}

impl<Q: CandidateQueue, K: CandidateSink> Uploader<Q, K> {
    pub(crate) fn submit(&mut self, browsing: bool, clock: &impl Clock) -> Result<(), CoreError> {
        let Some(sink) = self.sink.as_mut() else {
            return Ok(());
        };
        if !browsing {
            return Ok(());
        }
        let accepted = submit_candidates(CandidateSource::Browsing, &mut self.queue, sink, clock)?;
        self.sent = self.sent.saturating_add(accepted);
        Ok(())
    }
}
