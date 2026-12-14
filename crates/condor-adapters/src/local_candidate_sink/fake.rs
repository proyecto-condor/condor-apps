use condor_engine::{Candidate, CandidateSink, CandidateSource, SubmitError};

/// A sink that is always offline, to prove candidates wait and nothing breaks.
#[derive(Debug, Clone, Copy, Default)]
pub struct OfflineCandidateSink;

impl CandidateSink for OfflineCandidateSink {
    fn submit(&mut self, _: CandidateSource, _: &[Candidate]) -> Result<u32, SubmitError> {
        Err(SubmitError::Unavailable)
    }
}
