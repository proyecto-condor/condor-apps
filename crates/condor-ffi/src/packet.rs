use std::fmt;

use condor_dns::Query;
use condor_engine::{Verdict, check_domain};

use crate::Runtime;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum ForwardReason {
    NotActive,
    InvalidPacket,
    NotListed,
    CoreUnavailable,
}

#[derive(PartialEq, Eq, uniffi::Enum)]
pub enum PacketAction {
    Forward { reason: ForwardReason },
    Respond { packet: Vec<u8> },
}

impl fmt::Debug for PacketAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Forward { reason } => f.debug_struct("Forward").field("reason", reason).finish(),
            Self::Respond { .. } => f.write_str("Respond(..)"),
        }
    }
}

pub(crate) fn handle(runtime: &Runtime, packet: &[u8]) -> PacketAction {
    let Some(list) = runtime.list.as_ref().filter(|_| runtime.running) else {
        return PacketAction::Forward {
            reason: ForwardReason::NotActive,
        };
    };
    if packet.len() > u16::MAX as usize {
        return PacketAction::Forward {
            reason: ForwardReason::InvalidPacket,
        };
    }
    let Ok(query) = Query::parse(packet) else {
        return PacketAction::Forward {
            reason: ForwardReason::InvalidPacket,
        };
    };
    if check_domain(list, query.name()) == Verdict::Allow {
        return PacketAction::Forward {
            reason: ForwardReason::NotListed,
        };
    }
    // A negative reply contains only the header and question (at most 271 bytes).
    let mut response = [0; 512];
    match query.write_nxdomain(&mut response) {
        Ok(len) => PacketAction::Respond {
            packet: response[..len].to_vec(),
        },
        Err(_) => PacketAction::Forward {
            reason: ForwardReason::InvalidPacket,
        },
    }
}
