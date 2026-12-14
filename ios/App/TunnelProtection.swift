import NetworkExtension
import os

@MainActor
final class TunnelProtection: Protection {
    private let log = Logger(subsystem: "org.proyectocondor.app", category: "protection")
    private var manager: NETunnelProviderManager?

    func isOn() async -> Bool {
        await loadedManager()?.connection.status == .connected
    }

    func turnOn() async throws {
        let manager = await loadedManager() ?? NETunnelProviderManager()
        let configuration = NETunnelProviderProtocol()
        configuration.providerBundleIdentifier =
            Bundle.main.object(forInfoDictionaryKey: "CondorTunnelBundleIdentifier") as? String
        configuration.serverAddress = String(localized: "vpn.server")
        manager.protocolConfiguration = configuration
        manager.localizedDescription = String(localized: "vpn.name")
        manager.isEnabled = true
        // Connects with the phone and again whenever the system stops the tunnel.
        manager.onDemandRules = [NEOnDemandRuleConnect()]
        manager.isOnDemandEnabled = true

        try await manager.saveToPreferences()
        try await manager.loadFromPreferences()
        try manager.connection.startVPNTunnel()
        self.manager = manager
    }

    func status() async -> Status? {
        guard let session = manager?.connection as? NETunnelProviderSession else { return nil }
        return await withCheckedContinuation { continuation in
            do {
                try session.sendProviderMessage(StatusMessage.request) { data in
                    continuation.resume(returning: data.flatMap(StatusMessage.decode))
                }
            } catch {
                log.error("status request: \(error.localizedDescription, privacy: .public)")
                continuation.resume(returning: nil)
            }
        }
    }

    private func loadedManager() async -> NETunnelProviderManager? {
        if let manager {
            return manager
        }
        do {
            manager = try await NETunnelProviderManager.loadAllFromPreferences().first
        } catch {
            log.error("load preferences: \(error.localizedDescription, privacy: .public)")
        }
        return manager
    }
}
