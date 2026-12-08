//! Pure blocking rules: no IO, no async, no clock.

mod domain;
mod domain_hash;
mod error;
mod match_domain;
mod threat_list;

pub use domain::Domain;
pub use domain_hash::DomainHash;
pub use error::DomainError;
pub use match_domain::{Verdict, match_domain};
pub use threat_list::ThreatList;
