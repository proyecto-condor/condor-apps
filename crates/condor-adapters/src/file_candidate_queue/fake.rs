use condor_engine::{Candidate, CandidateQueue, CandidateSource, QueueError};

/// A queue whose storage always fails, to prove contribution errors never stop filtering.
#[derive(Debug, Clone, Copy, Default)]
pub struct BrokenCandidateQueue;

impl CandidateQueue for BrokenCandidateQueue {
    fn push(&mut self, _: CandidateSource, _: &Candidate) -> Result<(), QueueError> {
        Err(QueueError::Unwritable)
    }

    fn pending(&self, _: CandidateSource, _: usize) -> Result<Vec<Candidate>, QueueError> {
        Err(QueueError::Unreadable)
    }

    fn remove(&mut self, _: CandidateSource, _: &[Candidate]) -> Result<(), QueueError> {
        Err(QueueError::Unwritable)
    }

    fn clear(&mut self, _: CandidateSource) -> Result<(), QueueError> {
        Err(QueueError::Unwritable)
    }
}
