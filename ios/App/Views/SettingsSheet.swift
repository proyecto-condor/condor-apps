import SwiftUI

/// The two choices the person can make: sending rare domains, and the SMS filter (turned on in
/// iOS Settings, since apps cannot read messages).
struct SettingsSheet: View {
    @Environment(ProtectionModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    @Environment(\.openURL) private var openURL

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            SheetHeader(title: "settings.title") { dismiss() }
            VStack(spacing: 12) {
                browsing
                sms
            }
            Spacer(minLength: 0)
        }
        .padding(.horizontal, 20)
        .padding(.top, 22)
        .presentationDetents([.medium, .large])
        .sheetBackground()
    }

    private var browsing: some View {
        VStack(alignment: .leading, spacing: 14) {
            Toggle(isOn: Binding(
                get: { model.contributeBrowsing },
                set: { on in Task { await model.setContributeBrowsing(on) } }
            )) {
                VStack(alignment: .leading, spacing: 4) {
                    Text("settings.browsing.title")
                        .font(.body.weight(.semibold))
                        .foregroundStyle(.white)
                    Text("settings.browsing.detail")
                        .font(.footnote)
                        .foregroundStyle(Color("Secondary"))
                }
                .fixedSize(horizontal: false, vertical: true)
            }
            .tint(Color("Safe"))
            .accessibilityIdentifier("contribute-browsing")
            if model.isMock, model.contributeBrowsing, let sent = model.status?.candidatesSent {
                HStack {
                    Text("settings.browsing.sent")
                    Spacer()
                    Text(Int(sent), format: .number).monospacedDigit()
                        .accessibilityIdentifier("candidates-sent")
                }
                .font(.footnote)
                .foregroundStyle(Color("Secondary"))
                .accessibilityElement(children: .combine)
            }
        }
        .padding(18)
        .sheetCard(RoundedRectangle(cornerRadius: 24, style: .continuous))
    }

    private var sms: some View {
        VStack(alignment: .leading, spacing: 14) {
            VStack(alignment: .leading, spacing: 4) {
                Text("settings.sms.title")
                    .font(.body.weight(.semibold))
                    .foregroundStyle(.white)
                Text("settings.sms.detail")
                    .font(.footnote)
                    .foregroundStyle(Color("Secondary"))
                    .fixedSize(horizontal: false, vertical: true)
            }
            Button {
                if let url = URL(string: UIApplication.openSettingsURLString) {
                    openURL(url)
                }
            } label: {
                Text("settings.sms.open")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.white)
                    .padding(.horizontal, 18)
                    .padding(.vertical, 10)
                    .background(Capsule().fill(Color.white.opacity(0.14)))
                    .contentShape(Capsule())
            }
            .buttonStyle(.plain)
        }
        .padding(18)
        .frame(maxWidth: .infinity, alignment: .leading)
        .sheetCard(RoundedRectangle(cornerRadius: 24, style: .continuous))
    }
}
