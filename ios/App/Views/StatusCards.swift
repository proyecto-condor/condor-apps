import SwiftUI

/// What the core reports, on glass: today's blocks and the list in use.
struct StatusCards: View {
    let status: Status
    let showBlocks: () -> Void

    var body: some View {
        GlassGroup(spacing: 4) {
            VStack(spacing: 12) {
                if let last = status.recentBlocks.first {
                    LastBlockCard(block: last, action: showBlocks)
                        .transition(.move(edge: .bottom).combined(with: .opacity))
                }
                ViewThatFits(in: .horizontal) {
                    HStack(spacing: 12) { blocked; list }
                        .fixedSize(horizontal: false, vertical: true)
                    VStack(spacing: 12) { blocked; list }
                }
            }
        }
    }

    private var blocked: some View {
        Card {
            CardLabel("status.blockedToday", dot: Color("Danger"))
            Text(Int(status.blockedToday), format: .number)
                .font(.system(.largeTitle, weight: .semibold))
                .monospacedDigit()
                .contentTransition(.numericText())
                .foregroundStyle(.white)
                .accessibilityIdentifier("blocked-today")
        }
        .accessibilityElement(children: .combine)
    }

    private var list: some View {
        Card {
            CardLabel("status.lastSync", dot: nil)
            if let lastSync = status.lastSyncAt {
                Text(Date(timeIntervalSince1970: TimeInterval(lastSync)), format: .dateTime.day().month(.wide))
                    .font(.headline)
                    .foregroundStyle(.white)
            }
            if let version = status.listVersion {
                Text("status.versionValue \(Int(version))")
                    .font(.subheadline)
                    .monospacedDigit()
                    .foregroundStyle(Color("Secondary"))
            } else {
                Text("status.noList")
                    .font(.subheadline)
                    .foregroundStyle(Color("Secondary"))
            }
        }
        .accessibilityElement(children: .combine)
    }
}

/// The latest blocked site; opens today's list.
struct LastBlockCard: View {
    let block: BlockedSite
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            HStack(alignment: .center, spacing: 12) {
                VStack(alignment: .leading, spacing: 8) {
                    HStack {
                        CardLabel("status.lastBlock", dot: Color("Danger"))
                        Spacer(minLength: 8)
                        Text(Date(timeIntervalSince1970: TimeInterval(block.at)), format: .relative(presentation: .named, unitsStyle: .abbreviated))
                            .font(.footnote)
                            .foregroundStyle(Color("Secondary"))
                    }
                    DefangedSite(site: block.site)
                        .font(.system(.body, design: .monospaced, weight: .medium))
                        .lineLimit(2)
                }
                Image(systemName: "chevron.right")
                    .font(.footnote.weight(.semibold))
                    .foregroundStyle(Color("Secondary"))
                    .accessibilityHidden(true)
            }
            .padding(18)
            .frame(maxWidth: .infinity, alignment: .leading)
            .contentShape(RoundedRectangle(cornerRadius: 26, style: .continuous))
            .glass(RoundedRectangle(cornerRadius: 26, style: .continuous), interactive: true)
        }
        .buttonStyle(.plain)
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("last-block")
    }
}

/// A blocked address for people: defanged by the core, plain text, never a link.
struct DefangedSite: View {
    let site: String

    var body: some View {
        Text(verbatim: site)
            .foregroundStyle(.white)
            .minimumScaleFactor(0.7)
            .textSelection(.disabled)
    }
}

struct Card<Content: View>: View {
    @ViewBuilder let content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: 6) { content }
            .padding(18)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            .glass(RoundedRectangle(cornerRadius: 26, style: .continuous))
    }
}

struct CardLabel: View {
    let key: LocalizedStringKey
    let dot: Color?

    init(_ key: LocalizedStringKey, dot: Color?) {
        self.key = key
        self.dot = dot
    }

    var body: some View {
        HStack(spacing: 7) {
            if let dot {
                Circle().fill(dot).frame(width: 7, height: 7).accessibilityHidden(true)
            }
            Text(key)
                .font(.footnote.weight(.medium))
                .foregroundStyle(Color("Secondary"))
                .fixedSize(horizontal: false, vertical: true)
        }
    }
}
