#if DEBUG
import Foundation
import os

/// Network Extensions do not run in the simulator, so mock mode runs the real Rust core in
/// the app: the shipped test list, a fake resolver instead of the network, signals kept on
/// the device. A few fake queries go through it so the status shows the core's own counts.
@MainActor
final class MockProtection: Protection {
    private let log = Logger(subsystem: "org.proyectocondor.app", category: "mocks")
    private var core: CondorCore?

    func isOn() async -> Bool {
        core != nil
    }

    func turnOn() async throws {
        let folder = FileManager.default.temporaryDirectory
            .appendingPathComponent("condor-mocks", isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        guard let config = CoreConfig.make(listURL: folder.appendingPathComponent("list"), resolver: .fake)
        else {
            throw CoreError.InvalidConfig
        }
        let core = try CondorCore.start(config: config)
        do {
            try core.syncNow()
        } catch {
            log.error("sync: \(String(describing: error), privacy: .public)")
        }
        for packet in FakeQueries.packets {
            _ = core.handleDnsPacket(packet: packet)
        }
        self.core = core
    }

    func status() async -> Status? {
        core?.status()
    }
}
#endif
