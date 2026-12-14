//! The mobile composition root and the API Kotlin and Swift call through UniFFI.
//! It is the only crate that names concrete adapters.

// UniFFI's generated scaffolding is `unsafe extern "C"`; this crate writes no unsafe of its own.
#![allow(unsafe_code)]

mod condor_core;
mod config;
mod contribution;
mod datagram;
mod error;
mod filter;
mod message_filter;
mod uploader;

pub use condor_core::{CondorCore, forget_browsing_contribution};
pub use config::{CoreConfig, Resolver, Submission};
pub use error::CoreError;
pub use filter::{BlockedSite, DnsAction, Status};
pub use message_filter::{MessageVerdict, classify_message_text};

uniffi::setup_scaffolding!();
