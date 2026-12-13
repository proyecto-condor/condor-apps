#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use condor_engine::DomainHash;

fn core_with_test_list() -> Arc<MobileCore> {
    let core = MobileCore::new();
    core.runtime.lock().unwrap().list = Some(ThreatList::new(
        vec![DomainHash(0xd6f92dae9c13e016)],
        vec![DomainHash(0x2b2e82c12b319b6c)],
    ));
    core
}

fn query(name: &str, qtype: u16) -> Vec<u8> {
    let mut bytes = vec![0x12, 0x34, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in name.split('.') {
        bytes.push(label.len() as u8);
        bytes.extend_from_slice(label.as_bytes());
    }
    bytes.push(0);
    bytes.extend_from_slice(&qtype.to_be_bytes());
    bytes.extend_from_slice(&1u16.to_be_bytes());
    bytes
}

#[test]
fn production_constructor_never_claims_protection_without_a_verified_list() {
    let core = MobileCore::new();
    assert_eq!(core.status(), CoreStatus::NoVerifiedList);
    assert_eq!(core.start(), Err(CoreError::NoVerifiedList));
    assert_eq!(core.status(), CoreStatus::NoVerifiedList);
    assert_eq!(
        core.handle_dns_packet(query("fraud.test", 1)),
        PacketAction::Forward {
            reason: ForwardReason::NotActive
        }
    );
    core.stop().unwrap();
    core.stop().unwrap();
}

#[test]
fn a_stopped_core_forwards_and_can_restart_with_its_list() {
    let core = core_with_test_list();
    assert_eq!(core.status(), CoreStatus::Stopped);
    core.start().unwrap();
    assert_eq!(core.status(), CoreStatus::Active);
    core.stop().unwrap();
    assert_eq!(core.status(), CoreStatus::Stopped);
    assert_eq!(
        core.handle_dns_packet(query("fraud.test", 1)),
        PacketAction::Forward {
            reason: ForwardReason::NotActive
        }
    );
    core.start().unwrap();
    assert!(matches!(
        core.handle_dns_packet(query("fraud.test", 1)),
        PacketAction::Respond { .. }
    ));
}

#[test]
fn blocked_subdomains_receive_nxdomain_for_a_aaaa_and_https() {
    let core = core_with_test_list();
    core.start().unwrap();
    for qtype in [1, 28, 65] {
        let request = query("login.fraud.test", qtype);
        let PacketAction::Respond { packet } = core.handle_dns_packet(request.clone()) else {
            panic!("expected a blocking answer")
        };
        assert_eq!(&packet[..2], &request[..2]);
        assert_eq!(packet[2] & 0x80, 0x80);
        assert_eq!(packet[3] & 0x0f, 3);
        assert_eq!(&packet[12..], &request[12..]);
    }
}

#[test]
fn unlisted_domains_and_official_exceptions_are_forwarded() {
    let core = core_with_test_list();
    core.start().unwrap();
    for name in [
        "example.com",
        "official.fraud.test",
        "login.official.fraud.test",
    ] {
        assert_eq!(
            core.handle_dns_packet(query(name, 1)),
            PacketAction::Forward {
                reason: ForwardReason::NotListed
            }
        );
    }
}

#[test]
fn malformed_and_oversized_packets_fail_open() {
    let core = core_with_test_list();
    core.start().unwrap();
    let valid = query("fraud.test", 1);
    for end in 0..valid.len() {
        assert_eq!(
            core.handle_dns_packet(valid[..end].to_vec()),
            PacketAction::Forward {
                reason: ForwardReason::InvalidPacket
            }
        );
    }
    assert_eq!(
        core.handle_dns_packet(vec![0; 65536]),
        PacketAction::Forward {
            reason: ForwardReason::InvalidPacket
        }
    );
}

#[test]
fn a_busy_or_poisoned_core_does_not_block_the_packet_thread() {
    let core = core_with_test_list();
    core.start().unwrap();
    let guard = core.runtime.lock().unwrap();
    assert_eq!(core.status(), CoreStatus::Unavailable);
    assert_eq!(
        core.handle_dns_packet(query("fraud.test", 1)),
        PacketAction::Forward {
            reason: ForwardReason::CoreUnavailable
        }
    );
    drop(guard);
    let cloned = Arc::clone(&core);
    assert!(
        std::thread::spawn(move || {
            let _guard = cloned.runtime.lock().unwrap();
            panic!("test poisoning");
        })
        .join()
        .is_err()
    );
    assert_eq!(core.start(), Err(CoreError::Unavailable));
    assert_eq!(
        core.handle_dns_packet(query("fraud.test", 1)),
        PacketAction::Forward {
            reason: ForwardReason::CoreUnavailable
        }
    );
}

#[test]
fn diagnostics_never_print_dns_payloads() {
    let core = core_with_test_list();
    core.start().unwrap();
    assert_eq!(
        format!("{:?}", core.handle_dns_packet(query("fraud.test", 1))),
        "Respond(..)"
    );
}
