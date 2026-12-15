import NetworkExtension
import os

/// Receives only DNS packets (see `TunnelSettings`) and lets the Rust core decide each one.
/// Every failure lets the query through: Cóndor never leaves the user without internet.
/// Nothing here logs a queried name.
final class PacketTunnelProvider: NEPacketTunnelProvider {
    private let log = Logger(subsystem: "org.proyectocondor.app.tunnel", category: "tunnel")
    private let upstream = UpstreamResolver()
    private var core: CondorCore?
    private var syncTimer: DispatchSourceTimer?
    /// Sync sends candidates over the network: never on the packet path.
    private let syncQueue = DispatchQueue(label: "org.proyectocondor.app.tunnel.sync", qos: .utility)
    /// How often the list is checked and waiting candidates sent while the tunnel runs.
    private static let syncInterval: DispatchTimeInterval = .seconds(3_600)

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
        setTunnelNetworkSettings(TunnelSettings.make()) { [weak self] error in
            guard let self else { return }
            if let error {
                log.error("tunnel settings refused: \(error.localizedDescription, privacy: .public)")
                completionHandler(error)
                return
            }
            self.core = core
            readPackets(core)
            startSyncing(core)
            completionHandler(nil)
        }
    }

    override func stopTunnel(
        with reason: NEProviderStopReason,
        completionHandler: @escaping () -> Void
    ) {
        syncTimer?.cancel()
        syncTimer = nil
        do {
            try core?.stop()
        } catch {
            log.error("stop: \(String(describing: error), privacy: .public)")
        }
        core = nil
        completionHandler()
    }

    override func handleAppMessage(_ messageData: Data, completionHandler: ((Data?) -> Void)?) {
        switch ProviderMessage(messageData) {
        case .status:
            completionHandler?(core.flatMap { ProviderMessage.encode($0.status()) })
        case .contribution(let on):
            do {
                try core?.setContribution(browsing: on)
            } catch {
                log.error("contribution: \(String(describing: error), privacy: .public)")
            }
            completionHandler?(nil)
        case nil:
            completionHandler?(nil)
        }
    }

    private func readPackets(_ core: CondorCore) {
        packetFlow.readPackets { [weak self] packets, _ in
            guard let self, self.core === core else { return }
            for packet in packets {
                handle(packet, with: core)
            }
            if let site = core.takeBlockNotice() {
                BlockNotifier.post(site: site)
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

    /// Now and then every hour, off the packet path.
    private func startSyncing(_ core: CondorCore) {
        let timer = DispatchSource.makeTimerSource(queue: syncQueue)
        timer.schedule(deadline: .now(), repeating: Self.syncInterval, leeway: .seconds(300))
        timer.setEventHandler { [weak self, weak core] in
            guard let core else { return }
            do {
                try core.syncNow()
            } catch {
                self?.log.error("sync: \(String(describing: error), privacy: .public)")
            }
        }
        timer.resume()
        syncTimer = timer
    }

    private static func config() throws -> CoreConfig {
        guard
            let folder = SharedFolder.url,
            let config = CoreConfig.make(
                folder: folder,
                resolver: .upstream,
                submission: submission(),
                contributeBrowsing: ContributionSetting.shared?.browsing ?? false
            )
        else {
            throw CoreError.InvalidConfig
        }
        return config
    }

    /// `CONDOR_API_BASE` of the build; empty until `condor-backend` is live.
    private static func submission() -> Submission {
        let base = Bundle.main.object(forInfoDictionaryKey: "CondorApiBase") as? String ?? ""
        return base.isEmpty ? .off : .http(baseUrl: base)
    }
}
