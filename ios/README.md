# `ios`

Thin native layer in Swift. All decisions live in the Rust core (`crates/`); Swift only talks to the system. Mechanism: a local DNS-only packet tunnel ([ADR 0009](../docs/adr/0009-ios-local-dns-packet-tunnel.md)). iOS goes first, Android is paused ([ADR 0008](../docs/adr/0008-ios-first-android-paused.md)).

| Folder | What goes here |
|---|---|
| [`App/`](App/) | Container app (SwiftUI, iOS 17+, dark): the power control, the core's status on glass, the settings sheet. |
| [`PacketTunnel/`](PacketTunnel/) | `NEPacketTunnelProvider` extension that filters DNS on the device, posts block notifications and, with the opt-in, sends rare domains. |
| [`MessageFilter/`](MessageFilter/) | SMS/MMS filter extension: messages from unknown senders with a listed link go to Junk, offline. |
| `Shared/` | Swift and strings used by the app and the tunnel: the core's config, the provider messages, the opt-in setting, the block notification, `Localizable.xcstrings`. |
| `UITests/` | Mock-mode UI test (off → connecting → on, the late block and its notification, today's list, the opt-in) that also takes the README screenshots. |
| `Generated/`, `CondorCore.xcframework` | Built by the script below. Not committed. |
| `project.yml` | XcodeGen spec. `Condor.xcodeproj` is generated from it and committed so the project opens without XcodeGen. |

## Build

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
tools/build-ios-xcframework.sh          # from the repo root: core + Swift bindings
open ios/Condor.xcodeproj
```

After changing `project.yml`: `brew install xcodegen`, then `cd ios && xcodegen`, and commit the regenerated project.

From the command line:

```sh
cd ios
xcodebuild -project Condor.xcodeproj -scheme Condor \
  -destination 'platform=iOS Simulator,name=iPhone 17 Pro' build
xcodebuild -project Condor.xcodeproj -scheme Condor \
  -destination 'platform=iOS Simulator,name=iPhone 17 Pro' test      # mock-mode UI test
xcodebuild -project Condor.xcodeproj -scheme Condor \
  -destination 'generic/platform=iOS' CODE_SIGNING_ALLOWED=NO build  # device build, unsigned
```

## Deployment target and Liquid Glass

iOS 17. The app uses Apple's Liquid Glass (`glassEffect`, `GlassEffectContainer`, iOS 26 SDK, Xcode 26) where the system has it, and falls back to `.ultraThinMaterial` before iOS 26 (`App/Views/Glass.swift`). Why not 26: the audience keeps phones for years, and iOS 26 drops the iPhone XS and XR; Cóndor must protect them too. With Reduce Transparency both paths become an opaque surface; with Reduce Motion the aurora, the breathing rings and the connecting arc stand still.

## Mock mode

Network Extensions do not run in the iOS Simulator. Mock mode runs the real Rust core inside the app instead:

- Turn it on with the **Condor (Mocks)** scheme, the launch argument `-CondorMocks YES`, or `CONDOR_MOCKS=1` in the environment. `xcrun simctl launch <device> org.proyectocondor.app -CondorMocks YES` works too.
- The choice is made in one place, `App/AppEnvironment.swift`: `MockProtection` instead of `TunnelProtection`. It "connects" for 1.4 s, then starts the core with `Resolver.fake` (allowed queries are answered with `192.0.2.1`, no network), the shipped test list, signals kept on the device and `Submission.local` (candidates are counted, never sent; the HTTP sink is not even built), and sends seven fake queries through it: two listed `*.test` names, one rare domain (`tienda-nueva.test`, twice), popular and local names. Four seconds later it blocks `login.pagos-banco.test` and posts the local notification as the tunnel would. The opt-in lives in its own defaults suite (`condor-mocks`), and every mock run starts from a clean folder.
- Verified with `lsof` during the UI test: the app opened no internet socket in mock mode.
- The screen shows "Modo de prueba" while mocks are on.
- Compiled out of Release builds (`#if DEBUG`): there the flag is never read.

## Block experience

iOS gives the tunnel no block page, so a blocked site just fails to load in Safari. Cóndor adds, locally:

- a notification "Sitio bloqueado" with the defanged name (`login[.]pagos-banco[.]test`), once per site per 10 minutes and at most one every 30 seconds. Notification permission is asked once, when the person turns protection on; if denied, nothing is posted;
- on the main screen, "Último bloqueo" (the latest defanged name and how long ago) and, on tap, today's blocked sites. The core keeps them in memory only (at most 50, forgotten at midnight). The list holds hashes only, so no brand is shown.

## Settings sheet

The gear opens one sheet with:

- **Enviar sitios nuevos para revisión** (off by default): sends rare registrable domains for review ([ADR 0010](../docs/adr/0010-opt-in-contribution-of-rare-domains-and-sms-links.md)). Off deletes the queue at once, whether the tunnel runs or not.
- **Filtro de SMS**: one line on where iOS turns it on (*Ajustes › Apps › Mensajes › Desconocidos y spam*) and a button that opens Settings (iOS has no public link to the Messages page). There is no "send SMS links" toggle: iOS does not let the filter share anything with the app (ADR 0010).

## App Store privacy

- **Without the opt-in**: no data collected. Anonymous block signals (`{ hash, hour }` of an already-listed domain) are not linked to a person or device.
- **With "Enviar sitios nuevos para revisión"**: *Browsing History* (rare registrable domains with the hour, never full URLs), not linked to identity, not used for tracking, used for app functionality (fraud detection).
- The SMS filter reads messages from unknown senders on the phone only; nothing is collected.
- `CONDOR_API_BASE` (build setting, empty until `condor-backend` is live) is the only server the app talks to; the HTTP client uses the platform's TLS.

## Running on an iPhone

Not done yet. It needs an Apple Developer team with the **Network Extensions** capability (packet tunnel) and an App Group.

1. In Xcode, select the project, then the `Condor`, `PacketTunnel` and `MessageFilter` targets, *Signing & Capabilities*, and pick your team. Or set `DEVELOPMENT_TEAM` in `project.yml` locally and run `xcodegen` (don't commit your team ID).
2. The bundle IDs and the App Group are placeholders: `org.proyectocondor.app`, `org.proyectocondor.app.tunnel`, `org.proyectocondor.app.messagefilter`, `group.org.proyectocondor.app` (settings `APP_BUNDLE_ID`, `TUNNEL_BUNDLE_ID`, `MESSAGE_FILTER_BUNDLE_ID`, `APP_GROUP` in `project.yml`). Change them to IDs your team owns if those are taken.
3. Run the `Condor` scheme on the phone, tap the power control, allow notifications and accept the VPN permission. In Safari, `pagos-banco.test` must fail to resolve (and a "Sitio bloqueado" notification appear) and any normal site must load.
4. SMS filter: *Ajustes › Apps › Mensajes › Desconocidos y spam › Filtro de SMS*, pick Cóndor; an SMS from an unknown number with `hxxps://pagos-banco[.]test` must land in Junk.
5. Contribution: set `CONDOR_API_BASE` to a running `condor-backend`, turn the opt-in on, open a rare site and check the server received its registrable domain within the hour.

Until `condor-backend` distributes signed lists, the app ships [`tests/fixtures/lists/test-list.txt`](../tests/fixtures/lists/test-list.txt): four reserved `*.test` domains. A real phone with Cóndor blocks nothing else.
