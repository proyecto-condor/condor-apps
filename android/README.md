# `android`

Thin native layer in Kotlin. All logic lives in `crates/`. Mechanism: a local DNS-only VPN ([ADR 0011](../docs/adr/0011-android-local-vpn-app.md)).

| Folder | What goes here |
|---|---|
| [`app/`](app/) | The single screen (power control, status, settings sheet). Plain views, no UI libraries. |
| [`vpn/`](vpn/) | `VpnService` that carries only DNS and hands it to the core; block notifications; start with the phone. |

Android 5.0 (API 21) and later, 32 and 64 bits.

## Build

```sh
rustup target add armv7-linux-androideabi aarch64-linux-android x86_64-linux-android
tools/build-android-libs.sh            # needs ANDROID_HOME with an NDK: core + Kotlin bindings
cd android && ./gradlew assembleDebug  # JDK 17
```

One APK per processor plus a universal one, in `app/build/outputs/apk/debug/`. `-PcondorApiBase=https://…` sets the backend; without it, candidates stay on the phone.

## Checks on a device

`tools/android-compat.sh <apk> <dir>` installs on the connected phone or emulator, turns protection on, blocks a listed test domain, and keeps a screenshot of each step. CI runs it on the oldest and the newest version, Android 5 and 17 ([`android.yml`](../.github/workflows/android.yml)) and attaches the screenshots to the run.

## Not covered yet

- Strict "Private DNS" bypasses the filter and is not detected.
- Another VPN takes Cóndor's place: protection turns off, without a notice.
- Memory and battery on a real low-end phone; restrictions of each maker's battery saver.
- Release signing and the Play Store listing.
- No SMS filter: reading messages needs a permission Google Play restricts to messaging apps.
