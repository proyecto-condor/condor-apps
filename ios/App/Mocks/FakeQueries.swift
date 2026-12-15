#if DEBUG
import Foundation

/// What the system would write into the tunnel: IPv4/UDP queries for type A records.
/// Only reserved names: two are on the shipped test list, the `tienda-nueva.test` pair is one
/// rare domain (sent once with contribution on), the rest are popular or local.
enum FakeQueries {
    static let names = [
        "pagos-banco.test", "example.com", "verifica-cuenta.test", "example.org",
        "www.tienda-nueva.test", "cdn.tienda-nueva.test", "impresora.local",
    ]

    /// Blocked a few seconds after protection comes up, so the notification and the last-block
    /// card can be seen.
    static let lateBlock = "login.pagos-banco.test"

    static var packets: [Data] {
        names.enumerated().map { index, name in packet(asking: name, id: UInt16(index)) }
    }

    /// Checksums stay zero: the core reads packets the system has already checked.
    static func packet(asking name: String, id: UInt16) -> Data {
        var dns: [UInt8] = [UInt8(id >> 8), UInt8(id & 0xFF), 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0]
        for label in name.split(separator: ".") {
            dns.append(UInt8(label.utf8.count))
            dns += Array(label.utf8)
        }
        dns += [0, 0, 1, 0, 1]

        let udpLength = 8 + dns.count
        let totalLength = 20 + udpLength
        let ip: [UInt8] = [
            0x45, 0, UInt8(totalLength >> 8), UInt8(totalLength & 0xFF),
            0, 0, 0x40, 0, 64, 17, 0, 0,
            198, 18, 0, 2,
            198, 18, 0, 1,
        ]
        let udp: [UInt8] = [0xC3, 0x50, 0, 53, UInt8(udpLength >> 8), UInt8(udpLength & 0xFF), 0, 0]
        return Data(ip + udp + dns)
    }
}
#endif
