# `ios/App`

Container app in SwiftUI (iOS 17+, dark only): one screen, one permission (IO-2), a settings sheet.

- `Views/HomeView`: the wordmark, the mock marker, the gear; the power control (`PowerButton`) with the state in words; the core's status on glass (`StatusCards`: last block, blocked today, list date and version) once protection is on. `Aurora` is the light behind the glass: graphite when off, the green of "active" when on.
- `Views/SettingsSheet`: the browsing opt-in and the SMS filter line. `Views/BlockedSheet`: today's blocked sites, defanged, never links.
- `Views/Glass`: Liquid Glass on iOS 26, `.ultraThinMaterial` before, an opaque surface with Reduce Transparency.
- Color only with meaning: green for active, red only for blocked sites; everything else white and grays. SF everywhere, monospaced for addresses. Haptics on the power tap and when protection comes up. Reduce Motion stops every loop. Dynamic Type: the screen scrolls when the text outgrows it.
- `ProtectionModel`: the screen's state (`off`, `connecting`, `on`); refreshes every 3 s while visible (0.5 s while connecting). Asks for notification permission when the person turns protection on.
- `Protection`: the port the model uses. `TunnelProtection` saves an `NETunnelProviderManager` (the system asks for the VPN permission the first time), with an on-demand rule so it comes back with the phone; turning off disables on-demand first. It talks to the tunnel by provider message (`Shared/ProviderMessage`). `Mocks/MockProtection` (Debug only) runs the core in the app.
- `AppEnvironment`: the one place that chooses between them (see [mock mode](../README.md#mock-mode)).
- Every visible string is in `Shared/Localizable.xcstrings`, in neutral Spanish. No strings in Swift code.
- `Assets.xcassets`: app icon and wordmark from `condor-web/brands/logo/`, colors from `DESIGN.md` (`Danger` for blocked).
