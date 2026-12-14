//! Implementations of the `condor-engine` ports. Each module implements exactly one port and
//! ships its fake in `fake.rs`.

pub mod file_list_source;
pub mod file_list_store;
mod list_file;
pub mod local_signal_sink;
pub mod system_clock;

#[cfg(test)]
mod test_dir;
