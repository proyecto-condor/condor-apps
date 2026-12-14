use condor_domain::{
    Candidate, CandidateSource, Domain, DomainHash, PopularDomains, SeenDomains, rare_domain,
};

use crate::{CandidateQueue, Clock, QueueError};

/// Where the domains already sent are remembered between runs.
pub trait SeenStore {
    fn load(&self) -> Result<SeenDomains, QueueError>;
    fn save(&mut self, seen: &SeenDomains) -> Result<(), QueueError>;
    fn clear(&mut self) -> Result<(), QueueError>;
}

/// The person opted in and visited `visited`, which was not blocked: queue its registrable
/// domain if it is rare (ADR 0010). Returns whether one was queued.
pub fn contribute_visit(
    visited: &Domain,
    popular: &PopularDomains,
    seen: &mut SeenDomains,
    queue: &mut impl CandidateQueue,
    seen_store: &mut impl SeenStore,
    clock: &impl Clock,
) -> Result<bool, QueueError> {
    let Some(rare) = rare_domain(visited, popular, seen) else {
        return Ok(false);
    };
    let hash = DomainHash::from(&rare);
    queue.push(
        CandidateSource::Browsing,
        &Candidate::new(rare, None, clock.unix_seconds()),
    )?;
    seen.insert(hash);
    seen_store.save(seen)?;
    Ok(true)
}

/// The person turned browsing contribution off: nothing waiting is sent, and nothing about
/// what was sent stays on the phone.
pub fn stop_contributing(
    queue: &mut impl CandidateQueue,
    seen: &mut SeenDomains,
    seen_store: &mut impl SeenStore,
) -> Result<(), QueueError> {
    *seen = SeenDomains::new(seen.capacity());
    let cleared = queue.clear(CandidateSource::Browsing);
    seen_store.clear()?;
    cleared
}
