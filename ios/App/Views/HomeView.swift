import SwiftUI

/// The single screen: the state, what the core reports, and one control to turn it on.
struct HomeView: View {
    @Environment(ProtectionModel.self) private var model

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            header
            // The state keeps its place whether it is on or off; only the rows below change.
            Spacer(minLength: 40)
                .frame(maxHeight: 180)
            ProtectionState(isOn: model.isOn)
            if model.isOn, let status = model.status {
                StatusRows(status: status)
                    .padding(.top, 32)
            }
            Spacer(minLength: 40)
            if !model.isOn {
                TurnOnButton(isWorking: model.isTurningOn) {
                    Task { await model.turnOn() }
                }
            }
        }
        .padding(.horizontal, 24)
        .padding(.top, 12)
        .padding(.bottom, 16)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .background(Color(.systemBackground))
        .task { await model.watch() }
    }

    private var header: some View {
        HStack(alignment: .center) {
            Wordmark()
            Spacer()
            if model.isMock {
                MockMarker()
            }
        }
    }
}
