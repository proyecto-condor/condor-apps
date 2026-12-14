import SwiftUI

/// The brand kit's wordmark: ink letters on light, white on dark, the condor in brand red.
struct Wordmark: View {
    @ScaledMetric(relativeTo: .title) private var width = 104

    var body: some View {
        Image("Wordmark")
            .resizable()
            .scaledToFit()
            // Grows with Dynamic Type, but leaves room for the header's other item.
            .frame(width: min(width, 140))
            .accessibilityLabel(Text("brand.name"))
    }
}
