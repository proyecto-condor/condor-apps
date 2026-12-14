//! Use cases: they orchestrate the domain and the ports, and decide no rules.

mod candidate_queue;
mod check_domain;
mod classify_message;
mod contribute_visit;
mod flush_signals;
mod record_block;
mod signal_buffer;
mod submit_candidates;
mod sync_list;

pub use candidate_queue::{CandidateQueue, QueueError};
pub use check_domain::check_domain;
pub use classify_message::{MessageVerdict, classify_message};
pub use condor_domain::{
    BlockNotices, BlockSignal, Candidate, CandidateSource, DailyBlocks, Domain, DomainHash,
    ListSnapshot, POPULAR_HEADER, PopularDomains, RecentBlocks, SeenDomains, ThreatList, Verdict,
    defang,
};
pub use contribute_visit::{SeenStore, contribute_visit, stop_contributing};
pub use flush_signals::{SignalSink, SinkError, flush_signals};
pub use record_block::{Clock, record_block};
pub use signal_buffer::SignalBuffer;
pub use submit_candidates::{
    BATCH_SIZE, CandidateSink, ContributeError, SubmitError, submit_candidates,
};
pub use sync_list::{ListSource, ListStore, SourceError, StoreError, SyncError, sync_list};
