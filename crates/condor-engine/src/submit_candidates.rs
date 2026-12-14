use condor_domain::{Candidate, CandidateSource};
use thiserror::Error;

use crate::{CandidateQueue, Clock, QueueError};

/// The most candidates the server takes in one request.
pub const BATCH_SIZE: usize = 50;
/// Requests per call, so one call cannot keep the radio busy for long.
const MAX_BATCHES: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SubmitError {
    /// The server refused this batch (4xx): sending it again would fail again.
    #[error("the server rejected the candidates")]
    Rejected,
    /// The network or the server failed (5xx), or it asked to wait (429): the batch waits for
    /// the next try.
    #[error("the candidates could not be delivered")]
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ContributeError {
    #[error(transparent)]
    Queue(#[from] QueueError),
    #[error(transparent)]
    Submit(#[from] SubmitError),
}

/// Where candidates are sent for review.
pub trait CandidateSink {
    /// Returns how many the server accepted.
    fn submit(&mut self, source: CandidateSource, batch: &[Candidate]) -> Result<u32, SubmitError>;
}

/// Sends what waits for `source` in batches. Candidates too old to be accepted are dropped
/// unsent; so is a rejected batch. On any other failure the rest waits for the next call.
/// Returns how many were accepted.
pub fn submit_candidates(
    source: CandidateSource,
    queue: &mut impl CandidateQueue,
    sink: &mut impl CandidateSink,
    clock: &impl Clock,
) -> Result<u32, ContributeError> {
    let now = clock.unix_seconds();
    let mut accepted = 0u32;
    for _ in 0..MAX_BATCHES {
        let pending = queue.pending(source, BATCH_SIZE)?;
        if pending.is_empty() {
            break;
        }
        let (stale, batch): (Vec<_>, Vec<_>) = pending
            .into_iter()
            .partition(|candidate| candidate.is_stale(now));
        queue.remove(source, &stale)?;
        if batch.is_empty() {
            continue;
        }
        match sink.submit(source, &batch) {
            Ok(count) => accepted = accepted.saturating_add(count),
            Err(SubmitError::Rejected) => {}
            Err(error) => return Err(error.into()),
        }
        queue.remove(source, &batch)?;
    }
    Ok(accepted)
}
