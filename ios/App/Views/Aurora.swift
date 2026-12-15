import SwiftUI

/// The light behind the glass: soft blurred fields that drift slowly. Graphite when off, the
/// green of "active" when on. Still with Reduce Motion.
struct Aurora: View {
    let phase: Phase
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        TimelineView(.animation(minimumInterval: 1 / 30, paused: reduceMotion)) { timeline in
            let t = reduceMotion ? 0 : timeline.date.timeIntervalSinceReferenceDate
            GeometryReader { geo in
                let size = geo.size
                ZStack {
                    field(color: primary, size: size.width * 1.25, at: point(size, 0.50, 0.40, t, 0.05, 0.0))
                        .opacity(0.85)
                    field(color: secondary, size: size.width * 1.0, at: point(size, 0.15, 0.62, t, 0.07, 1.7))
                        .opacity(0.55)
                    field(color: secondary, size: size.width * 0.9, at: point(size, 0.88, 0.22, t, 0.06, 3.1))
                        .opacity(0.45)
                    field(color: secondary, size: size.width * 1.3, at: point(size, 0.60, 0.92, t, 0.04, 4.4))
                        .opacity(0.6)
                }
                .blur(radius: 70)
            }
        }
        .background(Color.black)
        .animation(.easeInOut(duration: 1.2), value: phase)
        .ignoresSafeArea()
        .accessibilityHidden(true)
    }

    private var primary: Color {
        switch phase {
        case .off: Color(white: 0.26)
        case .connecting: Color("Safe").opacity(0.30)
        case .on: Color("Safe").opacity(0.34)
        }
    }

    private var secondary: Color {
        switch phase {
        case .off: Color(red: 0.16, green: 0.18, blue: 0.22)
        case .connecting: Color("Safe").opacity(0.14)
        case .on: Color("Safe").opacity(0.22)
        }
    }

    private func field(color: Color, size: CGFloat, at center: CGPoint) -> some View {
        Circle()
            .fill(RadialGradient(colors: [color, color.opacity(0)], center: .center, startRadius: 0, endRadius: size / 2))
            .frame(width: size, height: size)
            .position(center)
    }

    /// A slow Lissajous drift around (x, y), in fractions of the screen.
    private func point(_ size: CGSize, _ x: Double, _ y: Double, _ t: Double, _ speed: Double, _ offset: Double) -> CGPoint {
        CGPoint(
            x: size.width * (x + 0.08 * sin(t * speed + offset)),
            y: size.height * (y + 0.05 * cos(t * speed * 0.8 + offset))
        )
    }
}
