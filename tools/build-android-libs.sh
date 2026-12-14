#!/usr/bin/env bash
# Builds the Rust core for Android: android/vpn/generated/jniLibs/<abi>/libcondor_ffi.so and the
# UniFFI Kotlin bindings in android/vpn/generated/kotlin. Both are build outputs, not committed.
set -euo pipefail

usage() {
  cat <<'USAGE'
Usage: tools/build-android-libs.sh [--debug]

Builds crates/condor-ffi for armeabi-v7a, arm64-v8a and x86_64 (Android 5.0 and later).

  --debug   build without optimizations (faster, larger)

Needs: ANDROID_NDK_HOME, or ANDROID_HOME with an NDK under ndk/, and the rustup targets
armv7-linux-androideabi, aarch64-linux-android and x86_64-linux-android.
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

ndk="${ANDROID_NDK_HOME:-$(ls -d "${ANDROID_HOME:?set ANDROID_HOME or ANDROID_NDK_HOME}"/ndk/* | tail -1)}"
case "$(uname -s)" in
  Linux) host=linux-x86_64 suffix="" ;;
  Darwin) host=darwin-x86_64 suffix="" ;;
  *) host=windows-x86_64 suffix=".cmd" ;;
esac
bin="$ndk/toolchains/llvm/prebuilt/$host/bin"
ar="$bin/llvm-ar"
[[ $host == windows-x86_64 ]] && ar="$ar.exe"

# Android ABI, Rust target and the NDK's compiler for API 21.
abis=(
  "armeabi-v7a armv7-linux-androideabi armv7a-linux-androideabi21"
  "arm64-v8a aarch64-linux-android aarch64-linux-android21"
  "x86_64 x86_64-linux-android x86_64-linux-android21"
)
cargo_flags=(-p condor-ffi --lib --locked)
[[ $profile == release ]] && cargo_flags+=(--release)

# 16 KB pages, which Android 15 devices may use.
export RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C strip=symbols"

out=android/vpn/generated
rm -rf "$out"
for entry in "${abis[@]}"; do
  read -r abi target clang <<<"$entry"
  upper="$(tr 'a-z-' 'A-Z_' <<<"$target")"
  export "CARGO_TARGET_${upper}_LINKER=$bin/$clang-clang$suffix"
  export "CC_${target//-/_}=$bin/$clang-clang$suffix"
  export "AR_${target//-/_}=$ar"
  cargo rustc "${cargo_flags[@]}" --target "$target" --crate-type cdylib
  mkdir -p "$out/jniLibs/$abi"
  cp "target/$target/$profile/libcondor_ffi.so" "$out/jniLibs/$abi/"
done

# The bindings are read from the library's own metadata; any of the three carries the same.
unset RUSTFLAGS
cargo rustc -p condor-ffi --lib --locked --crate-type cdylib
case "$(uname -s)" in
  Linux) library=target/debug/libcondor_ffi.so ;;
  Darwin) library=target/debug/libcondor_ffi.dylib ;;
  *) library=target/debug/condor_ffi.dll ;;
esac
cargo run --quiet --locked -p condor-ffi --features bindgen --bin uniffi-bindgen -- \
  generate --library "$library" --language kotlin --no-format --out-dir "$out/kotlin"

echo "Built $out/jniLibs and $out/kotlin ($profile)"
