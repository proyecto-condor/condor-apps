#if DEBUG
import Foundation
import os

/// Network Extensions do not run in the simulator, so mock mode runs the real Rust core in
/// the app: the shipped test list, a fake resolver instead of the network, signals kept on
/// the device, and candidates counted by a local sink (`Submission.local`): nothing is ever
/// sent. A few fake queries go through it so the screen shows the core's own counts.
@MainActor
final class MockProtection: Protection {
    /// How long the fake tunnel takes to come up, so the transition can be seen and tested.
    private static let connecting: Duration = .seconds(1.4)
    private static let lateBlock: Duration = .seconds(4)

    private let log = Logger(subsystem: "org.proyectocondor.app", category: "mocks")
    private let setting: ContributionSetting
    private var core: CondorCore?
    private var isConnecting = false

    init(setting: ContributionSetting) {
        self.setting = setting
    }

    func phase() async -> Phase {
        if isConnecting { return .connecting }
        return core == nil ? .off : .on
    }

    func turnOn() async throws {
        isConnecting = true
        defer { isConnecting = false }
        try await Task.sleep(for: Self.connecting)
        let folder = FileManager.default.temporaryDirectory
            .appendingPathComponent("condor-mocks", isDirectory: true)
        // Every mock run starts clean, so the counts are the same each time.
        try? FileManager.default.removeItem(at: folder)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        guard
            let config = CoreConfig.make(
                folder: folder,
                resolver: .fake,
                submission: .local,
                contributeBrowsing: setting.browsing
            )
        else {
            throw CoreError.InvalidConfig
        }
        let core = try CondorCore.start(config: config)
        self.core = core
        browse(with: core)
        blockLater(with: core)
    }

    func turnOff() async throws {
        try core?.stop()
        core = nil
    }

    func status() async -> Status? {
        core?.status()
    }

    func setContribution(_ on: Bool) async {
        guard let core else { return }
        do {
            try core.setContribution(browsing: on)
        } catch {
            log.error("contribution: \(String(describing: error), privacy: .public)")
        }
        if on {
            browse(with: core)
        }
    }

    /// The fake queries, then a sync: the list loads and waiting candidates go to the local sink.
    private func browse(with core: CondorCore) {
        sync(core)
        for packet in FakeQueries.packets {
            _ = core.handleDnsPacket(packet: packet)
        }
        sync(core)
    }

    /// One more listed name a moment later, announced as the tunnel would.
    private func blockLater(with core: CondorCore) {
        Task { [weak self] in
            try? await Task.sleep(for: Self.lateBlock)
            guard let self, self.core === core else { return }
            _ = core.handleDnsPacket(packet: FakeQueries.packet(asking: FakeQueries.lateBlock, id: 99))
            if let site = core.takeBlockNotice() {
                BlockNotifier.post(site: site)
            }
        }
    }

    private func sync(_ core: CondorCore) {
        do {
            try core.syncNow()
        } catch {
            log.error("sync: \(String(describing: error), privacy: .public)")
        }
    }
}
#endif
