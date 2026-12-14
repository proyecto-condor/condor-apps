import SwiftUI

@main
struct CondorApp: App {
    @State private var model = ProtectionModel(
        protection: AppEnvironment.protection(),
        isMock: AppEnvironment.isMock
    )

    var body: some Scene {
        WindowGroup {
            HomeView()
                .environment(model)
                // The app speaks neutral Spanish only, so dates follow it too.
                .environment(\.locale, Locale(identifier: "es"))
        }
    }
}
