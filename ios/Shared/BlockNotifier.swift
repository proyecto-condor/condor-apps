import UserNotifications

/// The local notification of a block: posted on the phone, by the phone. Nothing is sent.
enum BlockNotifier {
    /// Asked once, when the person turns protection on.
    static func requestPermission() async {
        _ = try? await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound])
    }

    /// `site` comes defanged from the core. Does nothing if notifications were denied.
    static func post(site: String) {
        let content = UNMutableNotificationContent()
        content.title = String(localized: "notification.blocked.title")
        content.body = String(format: String(localized: "notification.blocked.body"), site)
        content.sound = .default
        content.threadIdentifier = "blocks"
        let request = UNNotificationRequest(identifier: UUID().uuidString, content: content, trigger: nil)
        UNUserNotificationCenter.current().add(request)
    }
}
