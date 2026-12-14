import Foundation

/// How the app asks the tunnel for the core's `Status` and how the answer travels:
/// a provider message with a property list.
enum StatusMessage {
    static let request = Data("status".utf8)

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

        init(_ status: Status) {
            listVersion = status.listVersion
            lastSyncAt = status.lastSyncAt
            blockedToday = status.blockedToday
        }

        var status: Status {
            Status(listVersion: listVersion, lastSyncAt: lastSyncAt, blockedToday: blockedToday)
        }
    }
}
