import Foundation

/// The App Group container the app and its extensions share: the list the tunnel keeps, the
/// waiting candidates and the person's opt-in.
enum SharedFolder {
    static var group: String? {
        Bundle.main.object(forInfoDictionaryKey: "CondorAppGroup") as? String
    }

    static var url: URL? {
        group.flatMap { FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: $0) }
    }

    static var listURL: URL? {
        url?.appendingPathComponent("list")
    }
}
