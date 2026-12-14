import Observation
import os

@MainActor
@Observable
final class ProtectionModel {
    private(set) var isOn = false
    private(set) var status: Status?
    private(set) var isTurningOn = false
    let isMock: Bool

    @ObservationIgnored private let protection: Protection
    @ObservationIgnored private let log = Logger(subsystem: "org.proyectocondor.app", category: "model")

    init(protection: Protection, isMock: Bool) {
        self.protection = protection
        self.isMock = isMock
    }

    func turnOn() async {
        isTurningOn = true
        defer { isTurningOn = false }
        do {
            try await protection.turnOn()
        } catch {
            log.error("turn on: \(String(describing: error), privacy: .public)")
        }
        await refresh()
    }

    /// Keeps the screen current while it is visible.
    func watch() async {
        while !Task.isCancelled {
            await refresh()
            try? await Task.sleep(for: .seconds(3))
        }
    }

    private func refresh() async {
        isOn = await protection.isOn()
        status = isOn ? await protection.status() : nil
    }
}
