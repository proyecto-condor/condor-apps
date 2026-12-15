#!/usr/bin/env python3
"""Build UniFFI bindings or Android libraries using the pinned Rust toolchain."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / 'target'
GENERATED = ROOT / 'android/core/build/generated'
TARGETS = {
    'arm64-v8a': ('aarch64-linux-android', 'aarch64-linux-android'),
    'armeabi-v7a': ('armv7-linux-androideabi', 'armv7a-linux-androideabi'),
    'x86_64': ('x86_64-linux-android', 'x86_64-linux-android'),
}


def run(*args, env=None):
    subprocess.run(args, cwd=ROOT, env=env, check=True)


def bindings():
    run('cargo', 'build', '--locked', '--no-default-features', '-p', 'condor-ffi', '--lib')
    extension = 'dylib' if sys.platform == 'darwin' else 'so'
    library = TARGET / 'debug' / f'libcondor_ffi.{extension}'
    run('cargo', 'run', '--locked', '--no-default-features', '-p', 'condor-ffi', '--features', 'bindgen',
        '--bin', 'uniffi-bindgen', '--', 'generate', '--library', str(library),
        '--language', 'kotlin', '--no-format',
        '--out-dir', str(GENERATED / 'kotlin'))


def android(ndk):
    if not ndk:
        raise ValueError('Pass --ndk with the installed Android NDK path')
    host = 'darwin-x86_64' if sys.platform == 'darwin' else 'linux-x86_64'
    toolchain = Path(ndk) / 'toolchains/llvm/prebuilt' / host / 'bin'
    for abi, (target, clang_target) in TARGETS.items():
        linker = toolchain / f'{clang_target}26-clang'
        if not linker.is_file():
            raise ValueError(f'NDK linker not found: {linker}')
        env = os.environ.copy()
        key = target.upper().replace('-', '_')
        env[f'CARGO_TARGET_{key}_LINKER'] = str(linker)
        env[f'CARGO_TARGET_{key}_RUSTFLAGS'] = '-C link-arg=-Wl,-z,max-page-size=16384'
        run('cargo', 'build', '--locked', '--no-default-features', '--release', '-p', 'condor-ffi', '--lib',
            '--target', target, env=env)
        destination = GENERATED / 'jniLibs' / abi
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(TARGET / target / 'release/libcondor_ffi.so', destination)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=['bindings', 'android'])
    parser.add_argument('--ndk', help='Android NDK directory (android mode)')
    args = parser.parse_args()
    if sys.platform not in ('darwin', 'linux'):
        parser.error('The build currently supports macOS and Linux hosts')
    if args.mode == 'bindings':
        bindings()
    else:
        android(args.ndk)


if __name__ == '__main__':
    try:
        main()
    except (ValueError, subprocess.CalledProcessError) as error:
        print(f'Core build failed: {error}', file=sys.stderr)
        sys.exit(1)
