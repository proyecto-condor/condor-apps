import SwiftUI

/// Today's blocked sites, newest first. Defanged and never clickable.
struct BlockedSheet: View {
    let blocks: [BlockedSite]
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            SheetHeader(title: "status.blockedToday") { dismiss() }
            ScrollView {
                VStack(spacing: 0) {
                    ForEach(Array(blocks.enumerated()), id: \.offset) { index, block in
                        if index > 0 {
                            Rectangle()
                                .fill(Color.white.opacity(0.08))
                                .frame(height: 1)
                                .padding(.leading, 35)
                                .accessibilityHidden(true)
                        }
                        row(block)
                    }
                }
                .padding(.vertical, 4)
                .sheetCard(RoundedRectangle(cornerRadius: 24, style: .continuous))
            }
            .scrollBounceBehavior(.basedOnSize)
        }
        .padding(.horizontal, 20)
        .padding(.top, 22)
        .presentationDetents([.medium, .large])
        .sheetBackground()
    }

    private func row(_ block: BlockedSite) -> some View {
        HStack(spacing: 12) {
            Circle().fill(Color("Danger")).frame(width: 7, height: 7).accessibilityHidden(true)
            DefangedSite(site: block.site)
                .font(.system(.subheadline, design: .monospaced, weight: .medium))
                .lineLimit(1)
            Spacer(minLength: 8)
            Text(Date(timeIntervalSince1970: TimeInterval(block.at)), format: .dateTime.hour().minute())
                .font(.footnote)
                .monospacedDigit()
                .foregroundStyle(Color("Secondary"))
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 15)
        .accessibilityElement(children: .combine)
    }
}

/// A sheet's title and its close button.
struct SheetHeader: View {
    let title: LocalizedStringKey
    let close: () -> Void

    var body: some View {
        HStack {
            Text(title)
                .font(.title2.weight(.bold))
                .foregroundStyle(.white)
                .accessibilityAddTraits(.isHeader)
            Spacer()
            Button(action: close) {
                Image(systemName: "xmark")
                    .font(.body.weight(.semibold))
                    .foregroundStyle(.white)
                    .frame(width: 40, height: 40)
                    .glass(Circle(), interactive: true)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(Text("settings.close"))
        }
    }
}

extension View {
    /// iOS 26 gives partial sheets Liquid Glass on its own; before, a material.
    @ViewBuilder
    func sheetBackground() -> some View {
        if #available(iOS 26.0, *) {
            self
        } else {
            presentationBackground(.ultraThinMaterial)
        }
    }
}
