import SwiftUI

/// What the core reports, as label and value rows between hairlines.
struct StatusRows: View {
    let status: Status

    var body: some View {
        VStack(spacing: 0) {
            Hairline()
            Row(label: "status.blockedToday") {
                Text(Int(status.blockedToday), format: .number)
                    .accessibilityIdentifier("blocked-today")
            }
            Hairline()
            if let lastSync = status.lastSyncAt {
                Row(label: "status.lastSync") {
                    Text(Date(timeIntervalSince1970: TimeInterval(lastSync)), format: .dateTime.day().month(.wide).year())
                }
                Hairline()
            }
            Row(label: "status.listVersion") {
                if let version = status.listVersion {
                    Text(Int(version), format: .number)
                } else {
                    Text("status.noList")
                }
            }
            Hairline()
        }
    }
}

private struct Row<Value: View>: View {
    let label: LocalizedStringKey
    @ViewBuilder let value: Value

    var body: some View {
        ViewThatFits(in: .horizontal) {
            HStack(alignment: .firstTextBaseline, spacing: 16) {
                labelText
                Spacer(minLength: 0)
                valueText
            }
            VStack(alignment: .leading, spacing: 4) {
                labelText
                valueText
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.vertical, 14)
        .accessibilityElement(children: .combine)
    }

    private var labelText: some View {
        Text(label)
            .font(.subheadline)
            .foregroundStyle(Color("Secondary"))
            .fixedSize(horizontal: false, vertical: true)
    }

    private var valueText: some View {
        value
            .font(.body)
            .monospacedDigit()
            .foregroundStyle(Color("Ink"))
            .fixedSize(horizontal: false, vertical: true)
    }
}

private struct Hairline: View {
    var body: some View {
        Rectangle()
            .fill(Color("Hairline"))
            .frame(height: 1)
            .accessibilityHidden(true)
    }
}
