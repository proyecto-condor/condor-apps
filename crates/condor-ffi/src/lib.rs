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

mod packet;

use std::sync::{Arc, Mutex};

use condor_engine::ThreatList;
pub use packet::{ForwardReason, PacketAction};

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum CoreStatus {
    NoVerifiedList,
    Stopped,
    Active,
    Unavailable,
}

#[derive(Default)]
struct Runtime {
    // Populated only by a future verified-list adapter, never by Kotlin or a plain JSON file.
    list: Option<ThreatList>,
    running: bool,
}

#[derive(uniffi::Object)]
pub struct MobileCore {
    runtime: Mutex<Runtime>,
}

#[uniffi::export]
impl MobileCore {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            runtime: Mutex::new(Runtime::default()),
        })
    }

    /// The Android caller must check this result before establishing its VPN.
    pub fn start(&self) -> Result<(), CoreError> {
        let mut runtime = self.runtime.lock().map_err(|_| CoreError::Unavailable)?;
        if runtime.list.is_none() {
            return Err(CoreError::NoVerifiedList);
        }
        runtime.running = true;
        Ok(())
    }

    pub fn stop(&self) -> Result<(), CoreError> {
        let mut runtime = self.runtime.lock().map_err(|_| CoreError::Unavailable)?;
        runtime.running = false;
        Ok(())
    }

    pub fn status(&self) -> CoreStatus {
        let Ok(runtime) = self.runtime.try_lock() else {
            return CoreStatus::Unavailable;
        };
        match (&runtime.list, runtime.running) {
            (None, _) => CoreStatus::NoVerifiedList,
            (Some(_), false) => CoreStatus::Stopped,
            (Some(_), true) => CoreStatus::Active,
        }
    }

    /// DNS payload only, without IP/UDP headers. Forward means send the original bytes unchanged.
    pub fn handle_dns_packet(&self, packet: Vec<u8>) -> PacketAction {
        let Ok(runtime) = self.runtime.try_lock() else {
            return PacketAction::Forward {
                reason: ForwardReason::CoreUnavailable,
            };
        };
        packet::handle(&runtime, &packet)
    }
}

#[cfg(test)]
mod tests;
