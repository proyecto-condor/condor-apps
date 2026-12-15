#!/usr/bin/env bash
# Builds the Rust core for iOS: ios/CondorCore.xcframework and the Swift bindings in
# ios/Generated/CondorCore.swift. Both are build outputs and are not committed.
set -euo pipefail

usage() {
  cat <<'USAGE'
Usage: tools/build-ios-xcframework.sh [--debug]

Builds crates/condor-ffi for iOS devices (aarch64-apple-ios) and the simulator on Apple
silicon (aarch64-apple-ios-sim), then writes:
  ios/CondorCore.xcframework     static library + C header + module map
  ios/Generated/CondorCore.swift UniFFI Swift bindings

  --debug   build without optimizations (faster, larger)

Needs: rustup targets aarch64-apple-ios and aarch64-apple-ios-sim, and Xcode.
USAGE
}

profile=release
case "${1:-}" in
  -h | --help) usage; exit 0 ;;
  --debug) profile=debug ;;
  "") ;;
  *) usage >&2; exit 2 ;;
esac

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

targets=(aarch64-apple-ios aarch64-apple-ios-sim)
cargo_flags=(-p condor-ffi --lib --locked)
[[ $profile == release ]] && cargo_flags+=(--release)

# Matches the deployment target in ios/project.yml, so the linker does not warn.
export IPHONEOS_DEPLOYMENT_TARGET=17.0

for target in "${targets[@]}"; do
  cargo build "${cargo_flags[@]}" --target "$target"
done

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

library="target/${targets[0]}/$profile/libcondor_ffi.a"
cargo run --quiet --locked -p condor-ffi --features bindgen --bin uniffi-bindgen -- \
  generate --library "$library" --language swift --out-dir "$work/bindings"

mkdir -p "$work/headers" ios/Generated
cp "$work/bindings/CondorCoreFFI.h" "$work/headers/"
cp "$work/bindings/CondorCoreFFI.modulemap" "$work/headers/module.modulemap"
cp "$work/bindings/CondorCore.swift" ios/Generated/CondorCore.swift

rm -rf ios/CondorCore.xcframework
args=()
for target in "${targets[@]}"; do
  args+=(-library "target/$target/$profile/libcondor_ffi.a" -headers "$work/headers")
done
xcodebuild -create-xcframework "${args[@]}" -output ios/CondorCore.xcframework >/dev/null

echo "Built ios/CondorCore.xcframework and ios/Generated/CondorCore.swift ($profile)"
