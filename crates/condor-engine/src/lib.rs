//! Use cases: they orchestrate the domain and the ports, and decide no rules.

mod check_domain;
mod flush_signals;
mod record_block;
mod signal_buffer;
mod sync_list;

pub use check_domain::check_domain;
pub use condor_domain::{BlockSignal, DailyBlocks, DomainHash, ListSnapshot, ThreatList, Verdict};
pub use flush_signals::{SignalSink, SinkError, flush_signals};
pub use record_block::{Clock, record_block};
pub use signal_buffer::SignalBuffer;
pub use sync_list::{ListSource, ListStore, SourceError, StoreError, SyncError, sync_list};
