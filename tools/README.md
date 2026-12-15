# `tools`

Build scripts. Each one explains its usage with `--help`.

| Script | What it does |
|---|---|
| [`build-ios-xcframework.sh`](build-ios-xcframework.sh) | Builds `condor-ffi` for iOS devices and the Apple-silicon simulator, generates the UniFFI Swift bindings and writes `ios/CondorCore.xcframework` and `ios/Generated/CondorCore.swift` (not committed). |
| [`build-popular-domains.sh`](build-popular-domains.sh) | Rebuilds `data/popular-domains.bin` from the Majestic Million (see [`data/README.md`](../data/README.md)). |

`build_android_core.py` generates Kotlin bindings and cross-compiles the mobile
Rust library using the repository toolchain and lockfile. Run `--help` for modes.
The Android Gradle `:core` module invokes it automatically. macOS and Linux hosts
are supported; output is generated under `android/core/build/generated`.

The Android mode requires an NDK path and Rust targets for arm64, ARMv7 and x86_64.
It links native libraries with 16 KB page alignment. No keys or paid services are
required.

`run_android.py` powers `android/run`: discovers the SDK and toolchain, builds the
debug APK, selects or boots an emulator, installs and launches the manifest's
launcher Activity. `--build-only` avoids starting or touching a device. Emulator
startup logs are local ignored build output in `target/android-emulator.log`.
