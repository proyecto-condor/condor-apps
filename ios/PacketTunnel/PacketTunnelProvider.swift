import NetworkExtension
import os

/// Receives only DNS packets (see `TunnelSettings`) and lets the Rust core decide each one.
/// Every failure lets the query through: Cóndor never leaves the user without internet.
/// Nothing here logs a queried name.
final class PacketTunnelProvider: NEPacketTunnelProvider {
    private let log = Logger(subsystem: "org.proyectocondor.app.tunnel", category: "tunnel")
    private let upstream = UpstreamResolver()
    private var core: CondorCore?

    override func startTunnel(
        options: [String: NSObject]?,
        completionHandler: @escaping (Error?) -> Void
    ) {
        let core: CondorCore
        do {
            core = try CondorCore.start(config: Self.config())
        } catch {
            // Without a core no DNS is routed here, so the phone keeps its normal DNS.
            log.error("core did not start: \(String(describing: error), privacy: .public)")
            completionHandler(error)
            return
        }
        sync(core)
        setTunnelNetworkSettings(TunnelSettings.make()) { [weak self] error in
            guard let self else { return }
            if let error {
                log.error("tunnel settings refused: \(error.localizedDescription, privacy: .public)")
                completionHandler(error)
                return
            }
            self.core = core
            readPackets(core)
            completionHandler(nil)
        }
    }

    override func stopTunnel(
        with reason: NEProviderStopReason,
        completionHandler: @escaping () -> Void
    ) {
        do {
            try core?.stop()
        } catch {
            log.error("stop: \(String(describing: error), privacy: .public)")
        }
        core = nil
        completionHandler()
    }

    override func handleAppMessage(_ messageData: Data, completionHandler: ((Data?) -> Void)?) {
        guard messageData == StatusMessage.request, let status = core?.status() else {
            completionHandler?(nil)
            return
        }
        completionHandler?(StatusMessage.encode(status))
    }

    private func readPackets(_ core: CondorCore) {
        packetFlow.readPackets { [weak self] packets, _ in
            guard let self, self.core === core else { return }
            for packet in packets {
                handle(packet, with: core)
            }
            readPackets(core)
        }
    }

    private func handle(_ packet: Data, with core: CondorCore) {
        switch core.handleDnsPacket(packet: packet) {
        case .reply(let answer):
            write(answer)
        case .forward(let query):
            upstream.resolve(query) { [weak self] answer in
                guard let reply = core.relayAnswer(queryPacket: packet, answer: answer) else { return }
                self?.write(reply)
            }
        case .ignore:
            break
        }
    }

    private func write(_ packet: Data) {
        let family = packet.first.map { $0 >> 4 } == 6 ? AF_INET6 : AF_INET
        packetFlow.writePackets([packet], withProtocols: [NSNumber(value: family)])
    }

    private func sync(_ core: CondorCore) {
        do {
            try core.syncNow()
        } catch {
            log.error("sync: \(String(describing: error), privacy: .public)")
        }
    }

    private static func config() throws -> CoreConfig {
        let group = Bundle.main.object(forInfoDictionaryKey: "CondorAppGroup") as? String
        guard
            let group,
            let folder = FileManager.default.containerURL(
                forSecurityApplicationGroupIdentifier: group),
            let config = CoreConfig.make(
                listURL: folder.appendingPathComponent("list"), resolver: .upstream)
        else {
            throw CoreError.InvalidConfig
        }
        return config
    }
}
