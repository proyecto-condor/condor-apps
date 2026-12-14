use condor_domain::{Candidate, CandidateSource};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum QueueError {
    #[error("the waiting candidates cannot be read")]
    Unreadable,
    #[error("the waiting candidates could not be stored")]
    Unwritable,
}

/// Candidates waiting to be sent, one queue per source, kept between runs and shared by the
/// processes of the app. Bounded: past its capacity the oldest is dropped.
pub trait CandidateQueue {
    fn push(&mut self, source: CandidateSource, candidate: &Candidate) -> Result<(), QueueError>;
    /// The oldest `max` waiting, oldest first.
    fn pending(&self, source: CandidateSource, max: usize) -> Result<Vec<Candidate>, QueueError>;
    /// Removes these, wherever they are in the queue: others may have arrived meanwhile.
    fn remove(&mut self, source: CandidateSource, sent: &[Candidate]) -> Result<(), QueueError>;
    fn clear(&mut self, source: CandidateSource) -> Result<(), QueueError>;
}
