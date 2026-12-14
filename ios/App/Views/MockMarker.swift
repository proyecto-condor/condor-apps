import SwiftUI

/// Quiet and always there in mock mode, so a screenshot can never pass for real protection.
struct MockMarker: View {
    var body: some View {
        Text("mock.marker")
            .font(.caption.weight(.medium))
            .foregroundStyle(Color("Secondary"))
            .lineLimit(1)
            .padding(.horizontal, 10)
            .padding(.vertical, 4)
            .overlay(Capsule().strokeBorder(Color("Hairline"), lineWidth: 1))
            // A label for testers, not the content: it stops growing before it crowds the header.
            .dynamicTypeSize(...DynamicTypeSize.xxLarge)
            .accessibilityIdentifier("mock-marker")
    }
}
