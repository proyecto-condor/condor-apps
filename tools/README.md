# `tools`

Build scripts. Each one explains its usage with `--help`.

| Script | What it does |
|---|---|
| [`build-ios-xcframework.sh`](build-ios-xcframework.sh) | Builds `condor-ffi` for iOS devices and the Apple-silicon simulator, generates the UniFFI Swift bindings and writes `ios/CondorCore.xcframework` and `ios/Generated/CondorCore.swift` (not committed). |
| [`build-android-libs.sh`](build-android-libs.sh) | Builds `condor-ffi` for Android's three processors and generates the UniFFI Kotlin bindings into `android/vpn/generated/` (not committed). |
| [`android-compat.sh`](android-compat.sh) | Checks the Android app on a connected phone or emulator, with a screenshot per step. |
| [`build-threat-list.sh`](build-threat-list.sh) | Rebuilds `data/threat-list.txt`, the list the apps ship, from `condor-datos`. |
| [`build-popular-domains.sh`](build-popular-domains.sh) | Rebuilds `data/popular-domains.bin` from the Majestic Million (see [`data/README.md`](../data/README.md)). |


