import SwiftUI

/// The single screen: one big control that turns protection on and off, its state in words,
/// and what the core reports, on glass.
struct HomeView: View {
    @Environment(ProtectionModel.self) private var model
    @State private var showsSettings = false
    @State private var showsBlocks = false

    var body: some View {
        GeometryReader { geo in
            ScrollView {
                VStack(spacing: 0) {
                    header
                    Spacer(minLength: 24)
                    PowerButton(phase: model.phase, isBusy: model.isBusy) {
                        Task { await model.toggle() }
                    }
                    stateLabel
                        .padding(.top, -14)
                    Spacer(minLength: 32)
                    if model.phase == .on, let status = model.status {
                        StatusCards(status: status) { showsBlocks = true }
                            .transition(.move(edge: .bottom).combined(with: .opacity))
                    }
                }
                .padding(.horizontal, 20)
                .padding(.top, 8)
                .padding(.bottom, 12)
                .frame(minHeight: geo.size.height)
            }
            .scrollBounceBehavior(.basedOnSize)
        }
        .background(Aurora(phase: model.phase))
        .animation(.spring(response: 0.6, dampingFraction: 0.85), value: model.phase)
        .animation(.spring(response: 0.5, dampingFraction: 0.85), value: model.status?.recentBlocks.first?.site)
        .sheet(isPresented: $showsSettings) { SettingsSheet() }
        .sheet(isPresented: $showsBlocks) { BlockedSheet(blocks: model.status?.recentBlocks ?? []) }
        .task { await model.watch() }
    }

    private var header: some View {
        HStack(alignment: .center, spacing: 10) {
            Wordmark()
            Spacer()
            if model.isMock {
                MockMarker()
            }
            Button { showsSettings = true } label: {
                Image(systemName: "gearshape")
                    .font(.body.weight(.semibold))
                    .foregroundStyle(.white)
                    .frame(width: 44, height: 44)
                    .glass(Circle(), interactive: true)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(Text("settings.open"))
            .accessibilityIdentifier("settings")
        }
    }

    private var stateLabel: some View {
        Text(stateKey)
            .font(.system(.title2, weight: .semibold))
            .tracking(-0.3)
            .foregroundStyle(model.phase == .on ? Color.white : Color.white.opacity(0.75))
            .multilineTextAlignment(.center)
            .contentTransition(.opacity)
            .accessibilityIdentifier("protection-state")
    }

    private var stateKey: LocalizedStringKey {
        switch model.phase {
        case .off: "state.off"
        case .connecting: "state.connecting"
        case .on: "state.on"
        }
    }
}
