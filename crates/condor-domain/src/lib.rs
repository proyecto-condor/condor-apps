//! Pure blocking rules: no IO, no async, no clock.

mod block_signal;
mod daily_blocks;
mod domain;
mod domain_hash;
mod error;
mod list_snapshot;
mod match_domain;
mod threat_list;

pub use block_signal::BlockSignal;
pub use daily_blocks::DailyBlocks;
pub use domain::Domain;
pub use domain_hash::DomainHash;
pub use error::DomainError;
pub use list_snapshot::ListSnapshot;
pub use match_domain::{Verdict, match_domain};
pub use threat_list::ThreatList;
