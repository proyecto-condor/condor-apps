//! IP and UDP framing of the DNS datagrams the tunnel reads, so the native layers only move
//! bytes. IPv4 and IPv6 without extension headers; anything else is not a DNS datagram.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

const IPV4_MIN_HEADER: usize = 20;
const IPV6_HEADER: usize = 40;
const UDP_HEADER: usize = 8;
const UDP: u8 = 17;
const HOP_LIMIT: u8 = 64;

/// A UDP datagram read from the tunnel. Holds the addresses so the answer can go back.
#[derive(Clone, Copy)]
pub(crate) struct Datagram<'a> {
    source: IpAddr,
    destination: IpAddr,
    source_port: u16,
    destination_port: u16,
    payload: &'a [u8],
}

impl<'a> Datagram<'a> {
    /// `None` for anything that is not one whole UDP datagram.
    pub(crate) fn parse(packet: &'a [u8]) -> Option<Self> {
        match packet.first()? >> 4 {
            4 => Self::parse_v4(packet),
            6 => Self::parse_v6(packet),
            _ => None,
        }
    }

    pub(crate) fn payload(&self) -> &'a [u8] {
        self.payload
    }

    /// The datagram that carries `answer` back to whoever sent this one.
    pub(crate) fn reply(&self, answer: &[u8]) -> Option<Vec<u8>> {
        let udp_len = u16::try_from(UDP_HEADER + answer.len()).ok()?;
        let mut udp = Vec::with_capacity(usize::from(udp_len));
        udp.extend_from_slice(&self.destination_port.to_be_bytes());
        udp.extend_from_slice(&self.source_port.to_be_bytes());
        udp.extend_from_slice(&udp_len.to_be_bytes());
        udp.extend_from_slice(&[0, 0]);
        udp.extend_from_slice(answer);

        let mut packet = match (self.destination, self.source) {
            (IpAddr::V4(from), IpAddr::V4(to)) => ipv4_header(from, to, udp_len)?,
            (IpAddr::V6(from), IpAddr::V6(to)) => ipv6_header(from, to, udp_len),
            _ => return None,
        };
        let checksum = udp_checksum(self.destination, self.source, &udp);
        udp[6..8].copy_from_slice(&checksum.to_be_bytes());
        packet.extend_from_slice(&udp);
        Some(packet)
    }

    fn parse_v4(packet: &'a [u8]) -> Option<Self> {
        let header_len = usize::from(packet.first()? & 0x0F) * 4;
        let total_len = usize::from(be16(packet, 2)?);
        let fragment = be16(packet, 6)? & 0x3FFF;
        if header_len < IPV4_MIN_HEADER || total_len < header_len || fragment != 0 {
            return None;
        }
        if *packet.get(9)? != UDP {
            return None;
        }
        let source = Ipv4Addr::from(<[u8; 4]>::try_from(packet.get(12..16)?).ok()?);
        let destination = Ipv4Addr::from(<[u8; 4]>::try_from(packet.get(16..20)?).ok()?);
        Self::parse_udp(
            source.into(),
            destination.into(),
            packet.get(header_len..total_len)?,
        )
    }

    fn parse_v6(packet: &'a [u8]) -> Option<Self> {
        if *packet.get(6)? != UDP {
            return None;
        }
        let end = IPV6_HEADER + usize::from(be16(packet, 4)?);
        let source = Ipv6Addr::from(<[u8; 16]>::try_from(packet.get(8..24)?).ok()?);
        let destination = Ipv6Addr::from(<[u8; 16]>::try_from(packet.get(24..40)?).ok()?);
        Self::parse_udp(
            source.into(),
            destination.into(),
            packet.get(IPV6_HEADER..end)?,
        )
    }

    fn parse_udp(source: IpAddr, destination: IpAddr, segment: &'a [u8]) -> Option<Self> {
        let udp_len = usize::from(be16(segment, 4)?);
        if udp_len < UDP_HEADER {
            return None;
        }
        Some(Self {
            source,
            destination,
            source_port: be16(segment, 0)?,
            destination_port: be16(segment, 2)?,
            payload: segment.get(UDP_HEADER..udp_len)?,
        })
    }
}

fn be16(bytes: &[u8], at: usize) -> Option<u16> {
    let pair = bytes.get(at..at + 2)?;
    Some(u16::from_be_bytes([*pair.first()?, *pair.get(1)?]))
}

fn ipv4_header(from: Ipv4Addr, to: Ipv4Addr, udp_len: u16) -> Option<Vec<u8>> {
    const DONT_FRAGMENT: [u8; 2] = [0x40, 0];
    let total_len = udp_len.checked_add(IPV4_MIN_HEADER as u16)?;
    let mut header = Vec::with_capacity(IPV4_MIN_HEADER + usize::from(udp_len));
    header.extend_from_slice(&[0x45, 0]);
    header.extend_from_slice(&total_len.to_be_bytes());
    header.extend_from_slice(&[0, 0]);
    header.extend_from_slice(&DONT_FRAGMENT);
    header.extend_from_slice(&[HOP_LIMIT, UDP, 0, 0]);
    header.extend_from_slice(&from.octets());
    header.extend_from_slice(&to.octets());
    let checksum = Checksum::default().add(&header).finish();
    header[10..12].copy_from_slice(&checksum.to_be_bytes());
    Some(header)
}

fn ipv6_header(from: Ipv6Addr, to: Ipv6Addr, udp_len: u16) -> Vec<u8> {
    let mut header = Vec::with_capacity(IPV6_HEADER + usize::from(udp_len));
    header.extend_from_slice(&[0x60, 0, 0, 0]);
    header.extend_from_slice(&udp_len.to_be_bytes());
    header.extend_from_slice(&[UDP, HOP_LIMIT]);
    header.extend_from_slice(&from.octets());
    header.extend_from_slice(&to.octets());
    header
}

/// RFC 768: over a pseudo header with both addresses, the protocol and the UDP length.
fn udp_checksum(from: IpAddr, to: IpAddr, udp: &[u8]) -> u16 {
    let mut sum = Checksum::default();
    sum = match (from, to) {
        (IpAddr::V4(from), IpAddr::V4(to)) => sum.add(&from.octets()).add(&to.octets()),
        (from, to) => sum.add(&ip_bytes(from)).add(&ip_bytes(to)),
    };
    let checksum = sum
        .add(&[0, UDP])
        .add(&(udp.len() as u16).to_be_bytes())
        .add(udp)
        .finish();
    // Zero means "no checksum" in UDP, so a computed zero is sent as all ones.
    if checksum == 0 { 0xFFFF } else { checksum }
}

fn ip_bytes(address: IpAddr) -> [u8; 16] {
    match address {
        IpAddr::V4(ip) => ip.to_ipv6_mapped().octets(),
        IpAddr::V6(ip) => ip.octets(),
    }
}

/// The Internet checksum (RFC 1071). Every part but the last must have an even length.
#[derive(Default)]
struct Checksum(u32);

impl Checksum {
    fn add(self, bytes: &[u8]) -> Self {
        let mut sum = self.0;
        for pair in bytes.chunks(2) {
            let word = match *pair {
                [high, low] => u16::from_be_bytes([high, low]),
                [high] => u16::from_be_bytes([high, 0]),
                _ => 0,
            };
            sum = sum.wrapping_add(u32::from(word));
        }
        Self(sum)
    }

    fn finish(self) -> u16 {
        let mut sum = self.0;
        while sum > 0xFFFF {
            sum = (sum & 0xFFFF) + (sum >> 16);
        }
        !(sum as u16)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    pub(crate) const PHONE_V4: Ipv4Addr = Ipv4Addr::new(198, 18, 0, 2);
    pub(crate) const RESOLVER_V4: Ipv4Addr = Ipv4Addr::new(198, 18, 0, 1);
    const PHONE_V6: Ipv6Addr = Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 2);
    const RESOLVER_V6: Ipv6Addr = Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 1);

    /// What the system writes into the tunnel: a query from the phone to the virtual resolver.
    pub(crate) fn udp_v4(payload: &[u8]) -> Vec<u8> {
        let datagram = Datagram {
            source: RESOLVER_V4.into(),
            destination: PHONE_V4.into(),
            source_port: 53,
            destination_port: 50_000,
            payload: &[],
        };
        datagram.reply(payload).unwrap()
    }

    fn udp_v6(payload: &[u8]) -> Vec<u8> {
        let datagram = Datagram {
            source: RESOLVER_V6.into(),
            destination: PHONE_V6.into(),
            source_port: 53,
            destination_port: 50_000,
            payload: &[],
        };
        datagram.reply(payload).unwrap()
    }

    fn sums_to_zero(parts: &[&[u8]]) -> bool {
        parts
            .iter()
            .fold(Checksum::default(), |sum, part| sum.add(part))
            .finish()
            == 0
    }

    #[test]
    fn reads_an_ipv4_query() {
        let packet = udp_v4(b"dns-bytes");
        let datagram = Datagram::parse(&packet).unwrap();
        assert_eq!(datagram.payload(), b"dns-bytes");
        assert_eq!(datagram.source, IpAddr::from(PHONE_V4));
        assert_eq!(
            (datagram.source_port, datagram.destination_port),
            (50_000, 53)
        );
    }

    #[test]
    fn reads_an_ipv6_query() {
        let packet = udp_v6(b"dns-bytes");
        let datagram = Datagram::parse(&packet).unwrap();
        assert_eq!(datagram.payload(), b"dns-bytes");
        assert_eq!(datagram.destination, IpAddr::from(RESOLVER_V6));
    }

    #[test]
    fn ignores_bytes_after_the_ip_length() {
        let mut packet = udp_v4(b"dns");
        packet.extend_from_slice(b"padding");
        assert_eq!(Datagram::parse(&packet).unwrap().payload(), b"dns");
    }

    #[test]
    fn answers_ipv4_with_addresses_and_ports_swapped_and_valid_checksums() {
        let query = udp_v4(b"question");
        let reply = Datagram::parse(&query).unwrap().reply(b"answer!").unwrap();

        let back = Datagram::parse(&reply).unwrap();
        assert_eq!(back.payload(), b"answer!");
        assert_eq!(back.source, IpAddr::from(RESOLVER_V4));
        assert_eq!(back.destination, IpAddr::from(PHONE_V4));
        assert_eq!((back.source_port, back.destination_port), (53, 50_000));

        assert!(sums_to_zero(&[&reply[..20]]), "IPv4 header checksum");
        let udp = &reply[20..];
        let pseudo = [
            &reply[12..20],
            &[0, UDP],
            &(udp.len() as u16).to_be_bytes()[..],
        ]
        .concat();
        assert!(sums_to_zero(&[&pseudo, udp]), "UDP checksum");
    }

    #[test]
    fn answers_ipv6_with_a_valid_checksum() {
        let query = udp_v6(b"question");
        let reply = Datagram::parse(&query).unwrap().reply(b"answer").unwrap();

        assert_eq!(Datagram::parse(&reply).unwrap().payload(), b"answer");
        let udp = &reply[40..];
        let pseudo = [
            &reply[8..40],
            &[0, UDP],
            &(udp.len() as u16).to_be_bytes()[..],
        ]
        .concat();
        assert!(sums_to_zero(&[&pseudo, udp]), "UDP checksum");
    }

    #[test]
    fn rejects_what_is_not_one_whole_udp_datagram() {
        let good = udp_v4(b"dns");
        let mut tcp = good.clone();
        tcp[9] = 6;
        let mut fragment = good.clone();
        fragment[6] = 0x20;
        let mut long_ip = good.clone();
        long_ip[3] += 1;
        let mut long_udp = good.clone();
        long_udp[25] += 1;
        let mut short_header = good.clone();
        short_header[0] = 0x44;
        for packet in [
            &[][..],
            &[0x45][..],
            &good[..27],
            &tcp,
            &fragment,
            &long_ip,
            &long_udp,
            &short_header,
            &[0x50; 40][..],
        ] {
            assert!(Datagram::parse(packet).is_none(), "{packet:?}");
        }
    }

    #[test]
    fn never_panics_on_truncated_packets() {
        let packets = [udp_v4(b"some dns payload"), udp_v6(b"some dns payload")];
        for packet in &packets {
            for end in 0..packet.len() {
                let _ = Datagram::parse(&packet[..end]);
            }
        }
    }
}
