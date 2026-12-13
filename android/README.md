# Android

Thin Kotlin integration for Android 8+ (API 26). Domain matching, threat lists and
block signals belong to the Rust crates, not this layer.

## Current implementation

`:vpn` is an Android library containing a read-only network preflight for issue #5
(AD-1 and the private-DNS / competing-VPN risks). It does not create a VPN, intercept
packets, send traffic, request VPN consent or claim that the device is protected.
There is no installable app yet.

| Directory | Responsibility |
| --- | --- |
| `vpn/` | Read the original default network and DNS configuration before VPN startup. |
| `app/` | Planned single-screen app, VPN consent and local block page. |

## Build and test

Use JDK 17 or newer, Android SDK platform 36 and build-tools 35.0.0. Set
`ANDROID_HOME` to the SDK directory, or use an untracked `local.properties` file.
Gradle 8.14.9 is pinned with a distribution SHA-256; AGP 8.11.1 and Kotlin 2.1.20
are pinned in the root build. JUnit 4.13.2 is test-only. The only runtime dependency
is Kotlin's standard library; there is no analytics or UI framework.

```sh
cd android
./gradlew --no-daemon :vpn:lintDebug :vpn:testDebugUnitTest :vpn:assembleDebug
```

Output: `vpn/build/outputs/aar/vpn-debug.aar`. This contains the network preflight,
not the future Rust/UniFFI library or a production VPN. CI runs the same checks.
No signing key, Play account or paid service is needed.

## Next integration steps

1. Integrate the DNS parser and engine after PRs #11 and #12 land, and settle the
   signed-list contract with the adapters work in issue #3.
2. Add the minimal UniFFI surface and Rust cross-compilation/AAR packaging.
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
