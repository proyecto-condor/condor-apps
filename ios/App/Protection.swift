/// Turns protection on and reports on it. `TunnelProtection` drives the real Network
/// Extension; `MockProtection` runs the core in the app, for the simulator.
@MainActor
protocol Protection: AnyObject {
    func isOn() async -> Bool
    /// Asks for the VPN permission the first time.
    func turnOn() async throws
    func status() async -> Status?
}
