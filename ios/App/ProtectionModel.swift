import Observation
import os

@MainActor
@Observable
final class ProtectionModel {
    private(set) var phase: Phase = .off
    private(set) var status: Status?
    private(set) var isBusy = false
    private(set) var contributeBrowsing: Bool
    let isMock: Bool

    @ObservationIgnored private let protection: Protection
    @ObservationIgnored private let setting: ContributionSetting
    @ObservationIgnored private let log = Logger(subsystem: "org.proyectocondor.app", category: "model")

    init(protection: Protection, setting: ContributionSetting, isMock: Bool) {
        self.protection = protection
        self.setting = setting
        self.isMock = isMock
        contributeBrowsing = setting.browsing
    }

    func toggle() async {
        guard !isBusy else { return }
        isBusy = true
        defer { isBusy = false }
        do {
            if phase == .off {
                // The one moment the app asks: when the person turns protection on.
                await BlockNotifier.requestPermission()
                phase = .connecting
                try await protection.turnOn()
            } else {
                try await protection.turnOff()
            }
        } catch {
            log.error("toggle: \(String(describing: error), privacy: .public)")
        }
        await refresh()
    }

    func setContributeBrowsing(_ on: Bool) async {
        contributeBrowsing = on
        setting.browsing = on
        await protection.setContribution(on)
        await refresh()
    }

    /// Keeps the screen current while it is visible.
    func watch() async {
        while !Task.isCancelled {
            if !isBusy {
                await refresh()
            }
            try? await Task.sleep(for: .seconds(phase == .connecting ? 0.5 : 3))
        }
    }

    private func refresh() async {
        phase = await protection.phase()
        status = phase == .on ? await protection.status() : nil
    }
}
