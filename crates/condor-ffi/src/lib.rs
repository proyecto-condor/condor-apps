//! The mobile composition root and the API Kotlin and Swift call through UniFFI.
//! It is the only crate that names concrete adapters.

// UniFFI's generated scaffolding is `unsafe extern "C"`; this crate writes no unsafe of its own.
#![allow(unsafe_code)]

mod condor_core;
mod config;
mod datagram;
mod error;
mod filter;

pub use condor_core::CondorCore;
pub use config::{CoreConfig, Resolver};
pub use error::CoreError;
pub use filter::{DnsAction, Status};

uniffi::setup_scaffolding!();
