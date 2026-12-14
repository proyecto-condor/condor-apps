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

    @MainActor
    static func protection() -> Protection {
        #if DEBUG
        if isMock {
            return MockProtection()
        }
        #endif
        return TunnelProtection()
    }
}
