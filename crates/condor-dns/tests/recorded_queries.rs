//! Packets captured on loopback from two real DNS clients, for `*.test` names only.

#![allow(clippy::unwrap_used)]

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use condor_dns::{DnsError, Query};

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("../../../tests/fixtures/dns/", $name, ".bin")).as_slice()
    };
}

const A: u16 = 1;
const MX: u16 = 15;
const TXT: u16 = 16;
const AAAA: u16 = 28;

const RECORDED: [(&[u8], &str, u16); 6] = [
    (fixture!("windows-a"), "Banco-Falso.test", A),
    (fixture!("windows-aaaa"), "Banco-Falso.test", AAAA),
    (fixture!("c-ares-a"), "pagos-acueducto.test", A),
    (fixture!("c-ares-aaaa"), "pagos-acueducto.test", AAAA),
    (fixture!("c-ares-txt"), "pagos-acueducto.test", TXT),
    (fixture!("c-ares-mx"), "pagos-acueducto.test", MX),
];

const BLOCK_V4: IpAddr = IpAddr::V4(Ipv4Addr::new(10, 111, 0, 2));
const BLOCK_V6: Ipv6Addr = Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 2);

fn header(id: &[u8], rcode: u8, answers: u8) -> Vec<u8> {
    let mut bytes = id.to_vec();
    bytes.extend([0x81, 0x80 | rcode, 0, 1, 0, answers, 0, 0, 0, 0]);
    bytes
}

/// A query for `name`, given as raw labels.
fn query_for(labels: &[&[u8]]) -> Vec<u8> {
    let mut packet = vec![0xAB, 0xCD, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in labels {
        packet.push(label.len() as u8);
        packet.extend_from_slice(label);
    }
    packet.extend([0, 0, 1, 0, 1]);
    packet
}

#[test]
fn reads_recorded_queries() {
    for (packet, name, qtype) in RECORDED {
        let query = Query::parse(packet).unwrap();
        assert_eq!((query.name(), query.qtype()), (name, qtype));
    }
}

#[test]
fn nxdomain_echoes_id_and_question() {
    for (packet, ..) in RECORDED {
        let mut out = [0; 512];
        let len = Query::parse(packet)
            .unwrap()
            .write_nxdomain(&mut out)
            .unwrap();
        let mut expected = header(&packet[..2], 3, 0);
        expected.extend_from_slice(&packet[12..]);
        assert_eq!(&out[..len], expected);
    }
}

#[test]
fn address_of_the_queried_family_is_answered() {
    let v6 = BLOCK_V6.octets();
    for (packet, address, qtype, data) in [
        (
            fixture!("windows-a"),
            BLOCK_V4,
            A,
            [10, 111, 0, 2].as_slice(),
        ),
        (
            fixture!("windows-aaaa"),
            IpAddr::V6(BLOCK_V6),
            AAAA,
            v6.as_slice(),
        ),
    ] {
        let mut out = [0; 512];
        let query = Query::parse(packet).unwrap();
        let len = query.write_address(address, 60, &mut out).unwrap();
        let mut expected = header(&packet[..2], 0, 1);
        expected.extend_from_slice(&packet[12..]);
        expected.extend([
            0xC0,
            12,
            0,
            qtype as u8,
            0,
            1,
            0,
            0,
            0,
            60,
            0,
            data.len() as u8,
        ]);
        expected.extend_from_slice(data);
        assert_eq!(&out[..len], expected);
    }
}

#[test]
fn other_record_types_get_an_empty_answer() {
    for packet in [
        fixture!("c-ares-aaaa"),
        fixture!("c-ares-txt"),
        fixture!("c-ares-mx"),
    ] {
        let mut out = [0; 512];
        let query = Query::parse(packet).unwrap();
        let len = query.write_address(BLOCK_V4, 60, &mut out).unwrap();
        let mut expected = header(&packet[..2], 0, 0);
        expected.extend_from_slice(&packet[12..]);
        assert_eq!(&out[..len], expected);
    }
}

#[test]
fn ignores_records_after_the_question() {
    let mut packet = query_for(&[b"falso", b"test"]);
    packet[11] = 1;
    let question_end = packet.len();
    // An EDNS OPT record.
    packet.extend([0, 0, 41, 0x04, 0xD0, 0, 0, 0, 0, 0, 0]);

    let mut out = [0; 512];
    let query = Query::parse(&packet).unwrap();
    assert_eq!(query.name(), "falso.test");
    assert_eq!(query.write_nxdomain(&mut out), Ok(question_end));
}

#[test]
fn rejects_what_is_not_a_single_standard_query() {
    let valid = query_for(&[b"falso", b"test"]);
    for (index, value) in [(2, 0x81), (2, 0x29), (5, 0), (5, 2), (4, 1)] {
        let mut packet = valid.clone();
        packet[index] = value;
        assert_eq!(Query::parse(&packet).unwrap_err(), DnsError::Unsupported);
    }
}

#[test]
fn rejects_truncated_packets() {
    for (packet, ..) in RECORDED {
        for len in 0..packet.len() {
            assert_eq!(
                Query::parse(&packet[..len]).unwrap_err(),
                DnsError::Truncated
            );
        }
    }
}

#[test]
fn rejects_names_that_are_not_host_names() {
    for labels in [
        [b"falso.com".as_slice()].as_slice(),
        &[b"fal so"],
        &[b"fal\0so"],
        &[b"a\xC3\xB1o"],
    ] {
        assert_eq!(
            Query::parse(&query_for(labels)).unwrap_err(),
            DnsError::InvalidName
        );
    }

    let mut pointer = query_for(&[]);
    pointer.truncate(12);
    pointer.extend([0xC0, 0x0C, 0, 1, 0, 1]);
    assert_eq!(Query::parse(&pointer).unwrap_err(), DnsError::InvalidName);
}

#[test]
fn accepts_the_longest_name_and_no_longer() {
    let label = [b'a'; 63];
    let fits: [&[u8]; 4] = [&label, &label, &label, &label[..61]];
    let too_long: [&[u8]; 4] = [&label, &label, &label, &label[..62]];

    let packet = query_for(&fits);
    assert_eq!(Query::parse(&packet).unwrap().name().len(), 253);
    assert_eq!(
        Query::parse(&query_for(&too_long)).unwrap_err(),
        DnsError::InvalidName
    );
}

#[test]
fn the_longest_answer_takes_299_bytes() {
    let label = [b'a'; 63];
    let mut packet = query_for(&[&label, &label, &label, &label[..61]]);
    let qtype = packet.len() - 3;
    packet[qtype] = AAAA as u8;

    let mut out = [0; 512];
    let query = Query::parse(&packet).unwrap();
    let len = query
        .write_address(IpAddr::V6(BLOCK_V6), 60, &mut out)
        .unwrap();
    assert_eq!(len, 299);
}

#[test]
fn reads_the_root() {
    assert_eq!(Query::parse(&query_for(&[])).unwrap().name(), "");
}

#[test]
fn reports_a_buffer_that_is_too_small() {
    let query = Query::parse(fixture!("windows-a")).unwrap();
    let mut out = [0; 512];
    let needed = query.write_address(BLOCK_V4, 60, &mut out).unwrap();
    for len in 0..needed {
        assert_eq!(
            query.write_address(BLOCK_V4, 60, &mut out[..len]),
            Err(DnsError::BufferTooSmall)
        );
    }
}

#[test]
fn debug_output_hides_the_queried_name() {
    let mut packet = fixture!("c-ares-a").to_vec();
    let debug_of = |packet: &[u8]| format!("{:?}", Query::parse(packet).unwrap());
    let original = debug_of(&packet);
    assert!(!original.contains("acueducto"));

    // Same query for another name of the same length: nothing in the output may differ,
    // neither as text nor as raw bytes.
    packet[13..28].copy_from_slice(b"otro-dominio-xx");
    assert_eq!(debug_of(&packet), original);
}
