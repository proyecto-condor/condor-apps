//! Pure blocking rules: no IO, no async, no clock.

mod domain;
mod domain_hash;
mod error;

pub use domain::Domain;
pub use domain_hash::DomainHash;
pub use error::DomainError;
