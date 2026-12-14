import SwiftUI
import UserNotifications

@main
struct CondorApp: App {
    @UIApplicationDelegateAdaptor private var delegate: AppDelegate
    @State private var model = ProtectionModel(
        protection: AppEnvironment.protection(),
        setting: AppEnvironment.setting,
        isMock: AppEnvironment.isMock
    )

    var body: some Scene {
        WindowGroup {
            HomeView()
                .environment(model)
                // Dark-first: the glow and the glass are drawn for a dark room.
                .preferredColorScheme(.dark)
                // The app speaks neutral Spanish only, so dates follow it too.
                .environment(\.locale, Locale(identifier: "es"))
        }
    }
}

/// Shows a block notification as a banner even while the app is open.
final class AppDelegate: NSObject, UIApplicationDelegate, UNUserNotificationCenterDelegate {
    func application(
        _ application: UIApplication,
        didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil
    ) -> Bool {
        UNUserNotificationCenter.current().delegate = self
        return true
    }

    func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        willPresent notification: UNNotification
    ) async -> UNNotificationPresentationOptions {
        [.banner, .list, .sound]
    }
}
