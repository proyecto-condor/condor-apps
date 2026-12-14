use condor_engine::{
    CandidateQueue, Clock, Domain, PopularDomains, SeenDomains, SeenStore, contribute_visit,
    stop_contributing,
};

use crate::CoreError;

/// Browsing contribution inside the filter (ADR 0010): off unless the person turned it on, and
/// never on without the popular-domains set, since without it every domain would look rare.
pub(crate) struct Contribution<Q, Z> {
    pub(crate) queue: Q,
    pub(crate) seen_store: Z,
    popular: Option<PopularDomains>,
    seen: SeenDomains,
    /// The last failure, kept for the next sync to report: the hot path cannot.
    failure: Option<CoreError>,
}

impl<Q: CandidateQueue, Z: SeenStore> Contribution<Q, Z> {
    pub(crate) fn off(queue: Q, seen_store: Z) -> Self {
        Self {
            queue,
            seen_store,
            popular: None,
            seen: SeenDomains::new(0),
            failure: None,
        }
    }

    pub(crate) fn is_on(&self) -> bool {
        self.popular.is_some()
    }

    /// Turns it on with `popular`, or off: then the waiting candidates and the record of what
    /// was sent are deleted.
    pub(crate) fn set(&mut self, popular: Option<PopularDomains>) -> Result<(), CoreError> {
        match popular {
            Some(popular) => {
                self.seen = self.seen_store.load()?;
                self.popular = Some(popular);
            }
            None => {
                self.popular = None;
                stop_contributing(&mut self.queue, &mut self.seen, &mut self.seen_store)?;
            }
        }
        Ok(())
    }

    /// Called for every name the filter allowed. Reads nothing when it is off.
    pub(crate) fn visit(&mut self, name: &str, clock: &impl Clock) {
        let (Some(popular), Ok(visited)) = (&self.popular, Domain::parse(name)) else {
            return;
        };
        let result = contribute_visit(
            &visited,
            popular,
            &mut self.seen,
            &mut self.queue,
            &mut self.seen_store,
            clock,
        );
        if let Err(error) = result {
            self.failure = Some(error.into());
        }
    }

    pub(crate) fn take_failure(&mut self) -> Result<(), CoreError> {
        self.failure.take().map_or(Ok(()), Err)
    }
}
