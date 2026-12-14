//! Pure blocking rules: no IO, no async, no clock.

mod block_notices;
mod block_signal;
mod candidate;
mod daily_blocks;
mod domain;
mod domain_hash;
mod error;
mod hour;
mod links;
mod list_snapshot;
mod match_domain;
mod popular_domains;
mod rare_domain;
mod recent_blocks;
mod seen_domains;
mod threat_list;

pub use block_notices::BlockNotices;
pub use block_signal::BlockSignal;
pub use candidate::{Candidate, CandidateSource};
pub use daily_blocks::DailyBlocks;
pub use domain::Domain;
pub use domain_hash::DomainHash;
pub use error::DomainError;
pub use hour::start_of_hour;
pub use links::{Link, MAX_URL_LEN, extract_links};
pub use list_snapshot::ListSnapshot;
pub use match_domain::{Verdict, match_domain};
pub use popular_domains::{POPULAR_HEADER, PopularDomains};
pub use rare_domain::rare_domain;
pub use recent_blocks::{RecentBlocks, defang};
pub use seen_domains::SeenDomains;
pub use threat_list::ThreatList;
