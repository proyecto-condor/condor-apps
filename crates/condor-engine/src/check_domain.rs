use condor_domain::{Domain, ThreatList, Verdict, match_domain};

/// The hot path: no IO. A name that cannot be read is allowed, and not logged because it is
/// the user's browsing (CO-6).
pub fn check_domain(list: &ThreatList, name: &str) -> Verdict {
    Domain::parse(name).map_or(Verdict::Allow, |domain| match_domain(list, &domain))
}
