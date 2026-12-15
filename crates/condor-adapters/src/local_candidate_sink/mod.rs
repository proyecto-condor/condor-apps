pub mod fake;

use condor_engine::{Candidate, CandidateSink, CandidateSource, SubmitError};

/// Mock mode's sink: accepts every batch and counts it, and sends nothing anywhere.
#[derive(Debug, Clone, Copy, Default)]
pub struct LocalCandidateSink {
    accepted: u64,
}

impl LocalCandidateSink {
    pub fn accepted(&self) -> u64 {
        self.accepted
    }
}

impl CandidateSink for LocalCandidateSink {
    fn submit(&mut self, _: CandidateSource, batch: &[Candidate]) -> Result<u32, SubmitError> {
        let count = u32::try_from(batch.len()).unwrap_or(u32::MAX);
        self.accepted = self.accepted.saturating_add(u64::from(count));
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use condor_engine::Domain;

    use super::*;

    #[test]
    fn counts_every_candidate_it_accepts() {
        let mut sink = LocalCandidateSink::default();
        let candidate = Candidate::new(Domain::parse("a.test").unwrap(), None, 0);
        let batch = [candidate.clone(), candidate];
        assert_eq!(sink.submit(CandidateSource::Browsing, &batch), Ok(2));
        assert_eq!(sink.accepted(), 2);
    }
}
