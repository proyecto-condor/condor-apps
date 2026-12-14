# `ios/App`

Container app in SwiftUI (iOS 17+): one screen, one permission (IO-2).

- `HomeView` and `Views/`: the wordmark, the state (dot + words), the core's status rows (blocked today, list updated, list version) and one button to turn protection on. Follows `condor-web/DESIGN.md`: ink and grays, green only for "active", hairlines, system font, Dynamic Type, dark mode.
- `ProtectionModel`: the screen's state; refreshes every 3 s while visible.
- `Protection`: the port the model uses. `TunnelProtection` saves an `NETunnelProviderManager` (the system asks for the VPN permission the first time), with an on-demand rule so it comes back with the phone, and asks the tunnel for its status by provider message. `Mocks/MockProtection` (Debug only) runs the core in the app.
- `AppEnvironment`: the one place that chooses between them (see [mock mode](../README.md#mock-mode)).
- Every visible string is in `Localizable.xcstrings`, in neutral Spanish. No strings in Swift code.
- `Assets.xcassets`: app icon (light and dark) and wordmark from `condor-web/brands/logo/`, colors from `DESIGN.md`.
