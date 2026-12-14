import SwiftUI

/// The primary action: a dark pill, the brand's `InkPill`.
struct TurnOnButton: View {
    let isWorking: Bool
    let action: () -> Void
    @ScaledMetric(relativeTo: .body) private var height = 54

    var body: some View {
        Button(action: action) {
            ZStack {
                Text("action.turnOn")
                    .opacity(isWorking ? 0 : 1)
                if isWorking {
                    ProgressView()
                        .tint(Color(.systemBackground))
                }
            }
            .font(.body.weight(.semibold))
            .foregroundStyle(Color(.systemBackground))
            .frame(maxWidth: .infinity, minHeight: height)
            .background(Capsule().fill(Color("Ink")))
            .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .disabled(isWorking)
        .accessibilityIdentifier("turn-on")
    }
}
