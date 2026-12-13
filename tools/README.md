# Build tools

`build_android_core.py` generates Kotlin bindings and cross-compiles the mobile
Rust library using the repository toolchain and lockfile. Run `--help` for modes.
The Android Gradle `:core` module invokes it automatically. macOS and Linux hosts
are supported; output is generated under `android/core/build/generated`.

The Android mode requires an NDK path and Rust targets for arm64, ARMv7 and x86_64.
It links native libraries with 16 KB page alignment. No keys or paid services are
required. iOS XCFramework packaging remains planned.
