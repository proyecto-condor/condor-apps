# Build tools

`build_android_core.py` generates Kotlin bindings and cross-compiles the mobile
Rust library using the repository toolchain and lockfile. Run `--help` for modes.
The Android Gradle `:core` module invokes it automatically. macOS and Linux hosts
are supported; output is generated under `android/core/build/generated`.

The Android mode requires an NDK path and Rust targets for arm64, ARMv7 and x86_64.
It links native libraries with 16 KB page alignment. No keys or paid services are
required. iOS XCFramework packaging remains planned.

`run_android.py` powers `android/run`: discovers the SDK and toolchain, builds the
debug APK, selects or boots an emulator, installs and launches the manifest's
launcher Activity. `--build-only` avoids starting or touching a device. Emulator
startup logs are local ignored build output in `target/android-emulator.log`.
