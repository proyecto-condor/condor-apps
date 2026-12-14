import Foundation

/// The one place that decides between the real tunnel and mock mode.
enum AppEnvironment {
    /// Mock mode: launch argument `-CondorMocks YES` (the "Condor (Mocks)" scheme sets it) or
    /// `CONDOR_MOCKS=1` in the environment. Release builds never read either.
    static let isMock: Bool = {
        #if DEBUG
        UserDefaults.standard.bool(forKey: "CondorMocks")
            || ProcessInfo.processInfo.environment["CONDOR_MOCKS"] == "1"
        #else
        false
        #endif
    }()

    /// The App Group's defaults, which the tunnel reads; in mock mode the app's own, under a
    /// suite of their own so a test run never touches a real setting.
    static let setting: ContributionSetting = {
        #if DEBUG
        if isMock, let defaults = UserDefaults(suiteName: "condor-mocks") {
            return ContributionSetting(defaults: defaults)
        }
        #endif
        return ContributionSetting.shared ?? ContributionSetting(defaults: .standard)
    }()

    @MainActor
    static func protection() -> Protection {
        #if DEBUG
        if isMock {
            return MockProtection(setting: setting)
        }
        #endif
        return TunnelProtection()
    }
}
