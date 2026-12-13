//! Basic fuzzing, deterministic so a failure reproduces: no input may panic the parser.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use condor_dns::Query;

const SEED_PACKET: &[u8] = include_bytes!("../../../tests/fixtures/dns/windows-a.bin");

fn exercise(packet: &[u8]) {
    let Ok(query) = Query::parse(packet) else {
        return;
    };
    assert!(query.name().len() <= 253);
    // Smaller than some valid answers, so the bounds checks run too.
    let mut out = [0; 64];
    let _ = query.write_nxdomain(&mut out);
    let _ = query.write_address(IpAddr::V4(Ipv4Addr::LOCALHOST), 60, &mut out);

    // The README promises that any answer fits in 299 bytes.
    let mut out = [0; 299];
    assert!(query.write_nxdomain(&mut out).is_ok());
    assert!(
        query
            .write_address(IpAddr::V6(Ipv6Addr::LOCALHOST), 60, &mut out)
            .is_ok()
    );
}

/// xorshift64
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn survives_every_single_byte_change() {
    for index in 0..SEED_PACKET.len() {
        for value in 0..=u8::MAX {
            let mut packet = SEED_PACKET.to_vec();
            packet[index] = value;
            exercise(&packet);
        }
    }
}

#[test]
fn survives_random_bodies() {
    let mut state = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..200_000 {
        let len = (next(&mut state) % 600) as usize;
        let mut packet: Vec<u8> = (0..len).map(|_| next(&mut state) as u8).collect();
        // A valid header, so the bytes reach the name reader.
        if let Some(header) = packet.get_mut(..12) {
            header.copy_from_slice(&SEED_PACKET[..12]);
        }
        exercise(&packet);
    }
}
