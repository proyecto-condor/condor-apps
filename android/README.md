# Android

Thin Kotlin integration for Android 8+ (API 26). Domain matching, threat lists and
block signals belong to the Rust crates, not this layer.

## Current implementation

`:vpn` is an Android library containing a read-only network preflight for issue #5
(AD-1 and the private-DNS / competing-VPN risks). The library also provides tested IPv4/UDP transport primitives.
`:app` now contains the consent flow and a preliminary DNS-only VpnService.
It remains inactive because the real core rejects activation without a verified
list. The screen reports network problems and supports rechecking. See
`app/README.md` for TCP, recovery and real-device acceptance limitations.

| Directory | Responsibility |
| --- | --- |
| `core/` | Generated UniFFI bridge and Rust native libraries. |
| `vpn/` | Network preflight, IP/UDP framing and original-resolver transport. |
| `app/` | Status/consent screen and preliminary DNS service; block page remains planned. |

## Run the app

From the repository root:

```sh
./android/run --avd Pixel_6_Pro_API_35
./android/run --build-only
```

Use the name of an AVD installed on your machine (`emulator -list-avds`). With
no arguments, the command reuses the only running emulator or starts the first
installed AVD. It never selects a physical device implicitly; use `--serial` for
that. Multiple running emulators require an explicit selection.

The command finds the standard macOS/Linux SDK location and, on macOS, Android
Studio's bundled JDK when `JAVA_HOME` is unset. Environment variables take
precedence. Android Studio can also open `android/`, select `app`, and press Run.

APK: `android/app/build/outputs/apk/debug/app-debug.apk`. Re-run the command after
code changes; it rebuilds, installs over the existing app and restarts it. This
workflow does not provide Flutter/React Native hot reload.

## Build and test

Use JDK 17 or newer, Android SDK platform 36 and build-tools 35.0.0. Set
`ANDROID_HOME` to the SDK directory, or use an untracked `local.properties` file.
Gradle 8.14.9 is pinned with a distribution SHA-256; AGP 8.11.1 and Kotlin 2.1.20
are pinned in the root build. JUnit 4.13.2 is test-only. The core adds UniFFI 0.33.0
and JNA 5.19.1; there is no analytics or UI framework.

For `:core`, install Rust through rustup (the repository pins its version), Python 3
and NDK 29.0.14206865. Put Cargo on PATH, then install targets:

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
```

The core's production constructor reports `NoVerifiedList`; activation stays
unavailable until the signed-list adapter exists. No test list is shipped.

```sh
cd android
./gradlew --no-daemon :vpn:lintDebug :vpn:testDebugUnitTest :vpn:assembleDebug \
  :core:lintDebug :core:testDebugUnitTest :core:assembleDebug :app:lintDebug :app:assembleDebug
```

Outputs: `vpn/build/outputs/aar/vpn-debug.aar` and
`core/build/outputs/aar/core-debug.aar`. Neither is an installable APK.
The core AAR contains three native ABIs; its JNA runtime is a separate dependency.
JVM integration tests load the host Rust library. CI runs the same checks.
No signing key, Play account or paid service is needed.

## Next integration steps

1. Land the prerequisite DNS parser and engine PRs #11 and #12 (integrated locally
   for this branch), and settle the signed-list contract with issue #3.
2. Wire the verified-list adapter into the core; add synchronization and signals.
3. Implement DNS-only VpnService forwarding on the original network, lifecycle,
   consent and accurate protection state; re-evaluate on network changes.
4. Add the screen and block page, verify on emulators and real low-end devices,
   then prepare signed APK/Play distribution (AD-2 through AD-6).

The DNS response alone cannot display a custom page for arbitrary HTTPS sites
without certificate errors. The block-page behavior and impersonated-brand data
need coordination with the core before AD-4 can be considered complete.

Tooling note: with Gradle's `--warning-mode all`, AGP 8.11.1 emits a
`null-attribute-lookup` deprecation while generating its lint model. Lint itself,
unit tests and the AAR build pass. This is a build-plugin compatibility warning
for a future Gradle 10 upgrade; no warning suppression or lint baseline is used.

Project priority remains iOS first (ADR 0008). This branch preserves the existing
Android prototype; it does not change that release decision.
