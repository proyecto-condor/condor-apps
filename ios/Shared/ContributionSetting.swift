import Foundation

/// The person's opt-in to "Enviar sitios nuevos para revisión", off by default. Kept in the
/// App Group's defaults so the tunnel reads it when it starts.
struct ContributionSetting {
    private static let key = "contributeBrowsing"
    let defaults: UserDefaults

    var browsing: Bool {
        get { defaults.bool(forKey: Self.key) }
        nonmutating set { defaults.set(newValue, forKey: Self.key) }
    }

    static var shared: ContributionSetting? {
        SharedFolder.group.flatMap(UserDefaults.init(suiteName:)).map(ContributionSetting.init)
    }
}
