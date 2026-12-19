# 0011 · Android: a local VPN app in Kotlin

- **Status:** Proposed
- **Date:** 2026-12-13

## Context

[ADR 0008](0008-ios-first-android-paused.md) paused Android until the owner resumes it. This records the choices of a first Android app that mirrors the iOS one, for that moment. It depends on [ADR 0003](0003-local-dns-filtering-on-android.md).

## Decision

- Kotlin shell over the same `condor-ffi`; a `VpnService` that carries only DNS and forwards what is allowed to the network's own DNS server.
- `minSdk` 21 (Android 5.0), below the spec's Android 8, with one APK per processor, including 32-bit ones.
- Plain Android views and no UI libraries, for size.
- On Android the HTTP sink uses `rustls` with the Mozilla roots: the NDK ships no OpenSSL for `native-tls`. Other platforms keep the platform's TLS.
- A broken tunnel keeps protection wanted: the phone uses its normal DNS while it is tried again, and the ongoing notification says "Protección interrumpida".
- A blocked site is told by a notification, as on iOS; the block page of AD-4 is not possible with DNS answers alone.

## Rejected alternatives

- Jetpack Compose: several MB more for one screen.
- Building OpenSSL for Android: more build steps, and it doesn't build from Windows without extra tools.
- Answering blocked names with a local address to serve a block page: browsers reject it over HTTPS.

## Consequences

- Resuming Android (ADR 0008) is the owner's call; merging this app is that call.
- The bundled roots age with the dependency; an update brings new ones.
- Until signed lists exist (`condor-backend`), the app ships the confirmed threats of `condor-datos` ([`data/`](../../data/README.md)).
