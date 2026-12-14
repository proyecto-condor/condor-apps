import SwiftUI

/// The one loud thing on the screen: a dot in the state's color and the state in words.
struct ProtectionState: View {
    let isOn: Bool
    @ScaledMetric(relativeTo: .largeTitle) private var dot = 14

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            Circle()
                .fill(isOn ? Color("Safe") : Color("Muted"))
                .frame(width: dot, height: dot)
                .accessibilityHidden(true)
            Text(isOn ? "state.on" : "state.off")
                .font(.system(.largeTitle, weight: .bold))
                .tracking(-0.6)
                .foregroundStyle(Color("Ink"))
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("protection-state")
        }
        .accessibilityElement(children: .combine)
    }
}
