# `tools`

Build scripts. Each one explains its usage with `--help`.

| Script | What it does |
|---|---|
| [`build-ios-xcframework.sh`](build-ios-xcframework.sh) | Builds `condor-ffi` for iOS devices and the Apple-silicon simulator, generates the UniFFI Swift bindings and writes `ios/CondorCore.xcframework` and `ios/Generated/CondorCore.swift` (not committed). |
| [`build-popular-domains.sh`](build-popular-domains.sh) | Rebuilds `data/popular-domains.bin` from the Majestic Million (see [`data/README.md`](../data/README.md)). |

Planned: the Android `.aar` (paused, ADR 0008).
