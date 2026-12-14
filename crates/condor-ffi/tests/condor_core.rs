//! The composition root with its real adapters: the shipped test list, a list file on disk.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::path::PathBuf;

use condor_ffi::{CondorCore, CoreConfig, CoreError, DnsAction, Resolver};

const TEST_LIST: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/lists/test-list.txt"
);

fn fresh_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("condor-ffi-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn config(dir: &std::path::Path, resolver: Resolver) -> CoreConfig {
    CoreConfig {
        list_path: dir.join("list").to_string_lossy().into_owned(),
        source_path: TEST_LIST.to_owned(),
        resolver,
        utc_offset_seconds: 0,
    }
}

/// An IPv4/UDP query for `name`, type A, from the phone to the tunnel's resolver. The IP
/// checksum is left at zero: the core reads packets the system already checked.
fn query(name: &str) -> Vec<u8> {
    let mut dns = vec![0x12, 0x34, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in name.split('.') {
        dns.push(label.len() as u8);
        dns.extend_from_slice(label.as_bytes());
    }
    dns.extend_from_slice(&[0, 0, 1, 0, 1]);

    let total = (20 + 8 + dns.len()) as u16;
    let mut packet = vec![0x45, 0];
    packet.extend_from_slice(&total.to_be_bytes());
    packet.extend_from_slice(&[0, 0, 0x40, 0, 64, 17, 0, 0]);
    packet.extend_from_slice(&[198, 18, 0, 2, 198, 18, 0, 1]);
    packet.extend_from_slice(&50_000u16.to_be_bytes());
    packet.extend_from_slice(&53u16.to_be_bytes());
    packet.extend_from_slice(&((8 + dns.len()) as u16).to_be_bytes());
    packet.extend_from_slice(&[0, 0]);
    packet.extend_from_slice(&dns);
    packet
}

fn answer_rcode(action: DnsAction) -> u8 {
    let DnsAction::Reply { packet } = action else {
        panic!("expected a reply, got {action:?}");
    };
    packet[28 + 3] & 0x0F
}

#[test]
fn blocks_the_shipped_test_domains_after_the_first_sync() {
    let dir = fresh_dir("first-sync");
    let core = CondorCore::start(config(&dir, Resolver::Upstream)).unwrap();
    assert_eq!(core.status().list_version, None);

    core.sync_now().unwrap();

    assert_eq!(core.status().list_version, Some(1));
    for name in ["pagos-banco.test", "www.verifica-cuenta.test"] {
        assert_eq!(
            answer_rcode(core.handle_dns_packet(query(name))),
            3,
            "{name}"
        );
    }
    assert!(matches!(
        core.handle_dns_packet(query("example.com")),
        DnsAction::Forward { .. }
    ));
    assert_eq!(core.status().blocked_today, 2);
}

#[test]
fn the_next_start_uses_the_stored_list_without_the_source() {
    let dir = fresh_dir("restart");
    CondorCore::start(config(&dir, Resolver::Upstream))
        .unwrap()
        .sync_now()
        .unwrap();

    let mut offline = config(&dir, Resolver::Upstream);
    offline.source_path = dir.join("missing").to_string_lossy().into_owned();
    let core = CondorCore::start(offline).unwrap();

    assert_eq!(core.sync_now(), Err(CoreError::ListUnavailable));
    assert_eq!(
        answer_rcode(core.handle_dns_packet(query("pagos-banco.test"))),
        3
    );
}

#[test]
fn mock_mode_answers_everything_without_the_network() {
    let core = CondorCore::start(config(&fresh_dir("mock"), Resolver::Fake)).unwrap();
    core.sync_now().unwrap();
    assert_eq!(
        answer_rcode(core.handle_dns_packet(query("example.com"))),
        0
    );
    assert_eq!(
        answer_rcode(core.handle_dns_packet(query("pagos-banco.test"))),
        3
    );
}

#[test]
fn refuses_a_config_without_paths() {
    let mut empty = config(&fresh_dir("empty"), Resolver::Upstream);
    empty.list_path.clear();
    assert!(matches!(
        CondorCore::start(empty),
        Err(CoreError::InvalidConfig)
    ));
}
