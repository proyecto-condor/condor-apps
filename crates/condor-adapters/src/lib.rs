//! Implementations of the `condor-engine` ports. Each module implements exactly one port and
//! ships its fake in `fake.rs`.

pub mod file_candidate_queue;
pub mod file_list_source;
pub mod file_list_store;
pub mod file_seen_store;
#[cfg(feature = "http")]
pub mod http_candidate_sink;
mod list_file;
pub mod local_candidate_sink;
pub mod local_signal_sink;
pub mod system_clock;

#[cfg(test)]
mod test_dir;
