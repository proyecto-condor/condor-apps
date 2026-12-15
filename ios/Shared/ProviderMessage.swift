import Foundation

/// What the app asks the tunnel by provider message, and how the core's `Status` travels back
/// (a property list).
enum ProviderMessage: Equatable {
    case status
    /// The person turned "Enviar sitios nuevos para revisión" on or off.
    case contribution(Bool)

    var data: Data {
        switch self {
        case .status: Data("status".utf8)
        case .contribution(let on): Data((on ? "contribution on" : "contribution off").utf8)
        }
    }

    init?(_ data: Data) {
        switch String(decoding: data, as: UTF8.self) {
        case "status": self = .status
        case "contribution on": self = .contribution(true)
        case "contribution off": self = .contribution(false)
        default: return nil
        }
    }

    static func encode(_ status: Status) -> Data? {
        try? PropertyListEncoder().encode(Payload(status))
    }

    static func decode(_ data: Data) -> Status? {
        (try? PropertyListDecoder().decode(Payload.self, from: data))?.status
    }

    private struct Payload: Codable {
        let listVersion: UInt64?
        let lastSyncAt: UInt64?
        let blockedToday: UInt32
        let candidatesSent: UInt32
        let recentBlocks: [Block]

        struct Block: Codable {
            let site: String
            let at: UInt64
        }

        init(_ status: Status) {
            listVersion = status.listVersion
            lastSyncAt = status.lastSyncAt
            blockedToday = status.blockedToday
            candidatesSent = status.candidatesSent
            recentBlocks = status.recentBlocks.map { Block(site: $0.site, at: $0.at) }
        }

        var status: Status {
            Status(
                listVersion: listVersion,
                lastSyncAt: lastSyncAt,
                blockedToday: blockedToday,
                candidatesSent: candidatesSent,
                recentBlocks: recentBlocks.map { BlockedSite(site: $0.site, at: $0.at) }
            )
        }
    }
}
