//! Use cases: they orchestrate the domain and the ports, and decide no rules.

mod check_domain;
mod flush_signals;
mod record_block;
mod signal_buffer;

pub use check_domain::check_domain;
pub use condor_domain::{BlockSignal, DomainHash, ThreatList, Verdict};
pub use flush_signals::{SignalSink, SinkError, flush_signals};
pub use record_block::{Clock, record_block};
pub use signal_buffer::SignalBuffer;
