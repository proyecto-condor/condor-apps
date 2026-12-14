# `ios`

Thin native layer in Swift. All decisions live in the Rust core (`crates/`); Swift only talks to the system. Mechanism: a local DNS-only packet tunnel ([ADR 0009](../docs/adr/0009-ios-local-dns-packet-tunnel.md)). iOS goes first, Android is paused ([ADR 0008](../docs/adr/0008-ios-first-android-paused.md)).

| Folder | What goes here |
|---|---|
| [`App/`](App/) | Container app (SwiftUI, iOS 17+): the single screen and turning protection on. |
| [`PacketTunnel/`](PacketTunnel/) | `NEPacketTunnelProvider` extension that filters DNS on the device. |
| `Shared/` | Swift used by both targets: the core's config and the status message between them. |
| `UITests/` | Mock-mode UI test (turns protection on, checks the core's counts). |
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

## Mock mode

Network Extensions do not run in the iOS Simulator. Mock mode runs the real Rust core inside the app instead:

- Turn it on with the **Condor (Mocks)** scheme, the launch argument `-CondorMocks YES`, or `CONDOR_MOCKS=1` in the environment. `xcrun simctl launch <device> org.proyectocondor.app -CondorMocks YES` works too.
- The choice is made in one place, `App/AppEnvironment.swift`: `MockProtection` instead of `TunnelProtection`. It starts the core with `Resolver.fake` (allowed queries are answered with `192.0.2.1`, no network), the shipped test list and signals kept on the device, then sends four fake queries through it (two listed `*.test` names), so the status shows counts the core produced.
- The screen shows "Modo de prueba" while mocks are on.
- Compiled out of Release builds (`#if DEBUG`): there the flag is never read.

## Running on an iPhone

Not done yet. It needs an Apple Developer team with the **Network Extensions** capability (packet tunnel) and an App Group.

1. In Xcode, select the project, then the `Condor` and `PacketTunnel` targets, *Signing & Capabilities*, and pick your team. Or set `DEVELOPMENT_TEAM` in `project.yml` locally and run `xcodegen` (don't commit your team ID).
2. The bundle IDs and the App Group are placeholders: `org.proyectocondor.app`, `org.proyectocondor.app.tunnel`, `group.org.proyectocondor.app` (settings `APP_BUNDLE_ID`, `TUNNEL_BUNDLE_ID`, `APP_GROUP` in `project.yml`). Change them to IDs your team owns if those are taken.
3. Run the `Condor` scheme on the phone, tap *Activar protección* and accept the VPN permission. In Safari, `pagos-banco.test` must fail to resolve and any normal site must load.

Until `condor-backend` distributes signed lists, the app ships [`tests/fixtures/lists/test-list.txt`](../tests/fixtures/lists/test-list.txt): four reserved `*.test` domains. A real phone with Cóndor blocks nothing else.
