/// Where protection is, as the person sees it.
enum Phase: Equatable {
    case off
    /// The system is bringing the tunnel up.
    case connecting
    case on
}

/// Turns protection on and off and reports on it. `TunnelProtection` drives the real Network
/// Extension; `MockProtection` runs the core in the app, for the simulator.
@MainActor
protocol Protection: AnyObject {
    func phase() async -> Phase
    /// Asks for the VPN permission the first time.
    func turnOn() async throws
    func turnOff() async throws
    func status() async -> Status?
    /// The person's opt-in to sending rare domains. Off deletes what waits.
    func setContribution(_ on: Bool) async
}
