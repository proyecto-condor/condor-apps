use std::collections::VecDeque;

use condor_engine::{Candidate, CandidateSink, CandidateSource, SubmitError};

/// Answers each batch with the next scripted result (then accepts everything) and keeps what
/// it was given, so tests see exactly what would have been sent.
#[derive(Debug, Clone, Default)]
pub struct ScriptedCandidateSink {
    pub answers: VecDeque<Result<u32, SubmitError>>,
    pub received: Vec<(CandidateSource, Vec<Candidate>)>,
}

impl CandidateSink for ScriptedCandidateSink {
    fn submit(&mut self, source: CandidateSource, batch: &[Candidate]) -> Result<u32, SubmitError> {
        self.received.push((source, batch.to_vec()));
        self.answers
            .pop_front()
            .unwrap_or_else(|| Ok(u32::try_from(batch.len()).unwrap_or(u32::MAX)))
    }
}
