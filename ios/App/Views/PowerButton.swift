import SwiftUI

/// The one big control, as VPN apps have it: a glass disc with the power glyph. Rings breathe
/// while protection is on; an arc turns while it comes up.
struct PowerButton: View {
    let phase: Phase
    let isBusy: Bool
    let action: () -> Void

    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @ScaledMetric(relativeTo: .largeTitle) private var scaledDiameter = 176

    private var diameter: CGFloat { min(max(scaledDiameter, 156), 220) }
    private var safe: Color { Color("Safe") }

    var body: some View {
        Button(action: action) {
            ZStack {
                glow
                breathingRings
                track
                if phase == .connecting {
                    connectingArc
                }
                disc
            }
            .frame(width: diameter + 110, height: diameter + 110)
            .contentShape(Circle().inset(by: 55))
        }
        .buttonStyle(PressStyle())
        .disabled(isBusy && phase != .on)
        .animation(.spring(response: 0.55, dampingFraction: 0.72), value: phase)
        .sensoryFeedback(.impact(weight: .medium), trigger: isBusy) { _, busy in busy }
        .sensoryFeedback(.success, trigger: phase) { _, new in new == .on }
        .accessibilityLabel(Text(phase == .off ? "action.turnOn" : "action.turnOff"))
        .accessibilityValue(Text(stateKey))
        .accessibilityIdentifier("power")
    }

    private var stateKey: LocalizedStringKey {
        switch phase {
        case .off: "state.off"
        case .connecting: "state.connecting"
        case .on: "state.on"
        }
    }

    private var glow: some View {
        Circle()
            .fill(RadialGradient(colors: [safe.opacity(0.32), safe.opacity(0)], center: .center, startRadius: diameter * 0.2, endRadius: diameter * 0.95))
            .frame(width: diameter * 1.9, height: diameter * 1.9)
            .opacity(phase == .on ? 1 : phase == .connecting ? 0.35 : 0)
    }

    @ViewBuilder
    private var breathingRings: some View {
        if phase == .on {
            if reduceMotion {
                Circle()
                    .strokeBorder(safe.opacity(0.35), lineWidth: 1.5)
                    .frame(width: diameter + 44, height: diameter + 44)
            } else {
                TimelineView(.animation) { timeline in
                    let t = timeline.date.timeIntervalSinceReferenceDate
                    ZStack {
                        ForEach(0..<3, id: \.self) { index in
                            let progress = (t / 3.6 + Double(index) / 3).truncatingRemainder(dividingBy: 1)
                            Circle()
                                .strokeBorder(safe.opacity(0.45 * (1 - progress)), lineWidth: 1.5)
                                .frame(width: diameter + 8, height: diameter + 8)
                                .scaleEffect(1 + progress * 0.42)
                        }
                    }
                }
            }
        }
    }

    private var track: some View {
        Circle()
            .strokeBorder(Color.white.opacity(phase == .on ? 0 : 0.10), lineWidth: 1)
            .frame(width: diameter + 28, height: diameter + 28)
    }

    private var connectingArc: some View {
        TimelineView(.animation(paused: reduceMotion)) { timeline in
            let angle = reduceMotion ? 0 : timeline.date.timeIntervalSinceReferenceDate * 300
            Circle()
                .trim(from: 0, to: 0.24)
                .stroke(
                    AngularGradient(colors: [safe.opacity(0), safe], center: .center, startAngle: .degrees(0), endAngle: .degrees(86)),
                    style: StrokeStyle(lineWidth: 3, lineCap: .round)
                )
                .frame(width: diameter + 26, height: diameter + 26)
                .rotationEffect(.degrees(angle.truncatingRemainder(dividingBy: 360)))
        }
    }

    private var disc: some View {
        Image(systemName: "power")
            .font(.system(size: diameter * 0.30, weight: .medium))
            .foregroundStyle(glyphColor)
            .shadow(color: phase == .on ? safe.opacity(0.7) : .clear, radius: 12)
            .frame(width: diameter, height: diameter)
            .glass(Circle(), tint: phase == .on ? safe.opacity(0.12) : nil, interactive: true)
            .contentTransition(.symbolEffect(.replace))
    }

    private var glyphColor: Color {
        switch phase {
        case .off: Color.white.opacity(0.88)
        case .connecting: Color.white.opacity(0.55)
        case .on: safe
        }
    }
}

/// A slight press, released with a spring.
private struct PressStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(configuration.isPressed ? 0.96 : 1)
            .animation(.spring(response: 0.3, dampingFraction: 0.6), value: configuration.isPressed)
    }
}
