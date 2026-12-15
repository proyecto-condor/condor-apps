import NetworkExtension
import os

@MainActor
final class TunnelProtection: Protection {
    private let log = Logger(subsystem: "org.proyectocondor.app", category: "protection")
    private var manager: NETunnelProviderManager?

    func phase() async -> Phase {
        switch await loadedManager()?.connection.status {
        case .connected: .on
        case .connecting, .reasserting: .connecting
        default: .off
        }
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

    /// On-demand goes off first, or the system would bring the tunnel straight back.
    func turnOff() async throws {
        guard let manager = await loadedManager() else { return }
        manager.isOnDemandEnabled = false
        try await manager.saveToPreferences()
        manager.connection.stopVPNTunnel()
    }

    func status() async -> Status? {
        guard let data = await send(.status) else { return nil }
        return ProviderMessage.decode(data)
    }

    func setContribution(_ on: Bool) async {
        if await phase() == .on {
            _ = await send(.contribution(on))
        }
        // The tunnel may not be running: off also deletes what waits from here.
        guard !on, let folder = SharedFolder.url else { return }
        do {
            try forgetBrowsingContribution(sharedFolder: folder.path)
        } catch {
            log.error("forget: \(String(describing: error), privacy: .public)")
        }
    }

    private func send(_ message: ProviderMessage) async -> Data? {
        guard let session = manager?.connection as? NETunnelProviderSession else { return nil }
        return await withCheckedContinuation { continuation in
            do {
                try session.sendProviderMessage(message.data) { data in
                    continuation.resume(returning: data)
                }
            } catch {
                log.error("provider message: \(error.localizedDescription, privacy: .public)")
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
