#!/usr/bin/env python3
"""Build a debug APK and optionally launch it on a selected Android emulator."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]


def run(*args, capture=False):
    return subprocess.run(args, check=True, text=True, capture_output=capture,
                          cwd=ROOT, timeout=600).stdout


def setup():
    home = Path.home()
    os.environ['PATH'] = str(home / '.cargo/bin') + os.pathsep + os.environ['PATH']
    if not os.environ.get('JAVA_HOME') and sys.platform == 'darwin':
        studio = Path('/Applications/Android Studio.app/Contents/jbr/Contents/Home')
        if studio.is_dir():
            os.environ['JAVA_HOME'] = str(studio)
    candidates = [os.environ.get('ANDROID_HOME'), os.environ.get('ANDROID_SDK_ROOT')]
    properties = ROOT / 'android/local.properties'
    if properties.exists():
        candidates += [line.split('=', 1)[1] for line in properties.read_text().splitlines()
                       if line.startswith('sdk.dir=')]
    candidates += [home / 'Library/Android/sdk', home / 'Android/Sdk']
    sdk = next((Path(p) for p in candidates if p and (Path(p) / 'platform-tools/adb').is_file()), None)
    if sdk is None:
        raise ValueError('Set ANDROID_HOME to an Android SDK with platform-tools installed.')
    if not shutil.which('cargo'):
        raise ValueError('Install Rust with rustup first; see android/README.md.')
    os.environ['ANDROID_HOME'] = str(sdk)
    return sdk


def devices(adb):
    return [line.split()[0] for line in run(str(adb), 'devices', capture=True).splitlines()[1:]
            if len(line.split()) == 2 and line.split()[1] == 'device']


def emulator_device(adb, avd):
    for serial in devices(adb):
        if serial.startswith('emulator-'):
            name = run(str(adb), '-s', serial, 'emu', 'avd', 'name', capture=True).splitlines()[0]
            if name == avd:
                return serial
    return None


def select_device(sdk, args):
    adb = sdk / 'platform-tools/adb'
    run(str(adb), 'start-server', capture=True)
    connected = devices(adb)
    if args.serial:
        if args.serial not in connected:
            raise ValueError('The selected device is not connected and authorized.')
        return args.serial
    running = [s for s in connected if s.startswith('emulator-')]
    if not args.avd and len(running) == 1:
        return running[0]
    if not args.avd and len(running) > 1:
        raise ValueError('Multiple emulators are running. Select one with --serial or --avd.')
    emulator = sdk / 'emulator/emulator'
    avds = run(str(emulator), '-list-avds', capture=True).splitlines()
    if not avds:
        raise ValueError('Create an emulator in Android Studio Device Manager first.')
    avd = args.avd or avds[0]
    if avd not in avds:
        raise ValueError('Unknown AVD. Available: ' + ', '.join(avds))
    serial = emulator_device(adb, avd)
    if serial:
        return serial
    print(f'Starting emulator: {avd}', flush=True)
    log = ROOT / 'target/android-emulator.log'
    log.parent.mkdir(exist_ok=True)
    with log.open('w') as output:
        process = subprocess.Popen([str(emulator), '-avd', avd], stdout=output,
                                   stderr=subprocess.STDOUT, start_new_session=True)
    deadline = time.monotonic() + 180
    while time.monotonic() < deadline:
        serial = emulator_device(adb, avd)
        if serial:
            return serial
        if process.poll() is not None:
            raise ValueError(f'Emulator exited; inspect {log}.')
        time.sleep(2)  # Emulator registration in adb is asynchronous.
    raise ValueError('Emulator did not connect within 180 seconds.')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--build-only', action='store_true', help='Generate the debug APK without opening a device')
    device = parser.add_mutually_exclusive_group()
    device.add_argument('--avd', help='AVD name from emulator -list-avds')
    device.add_argument('--serial', help='Explicit adb serial, including an authorized physical device')
    args = parser.parse_args()
    sdk = setup()
    run(str(ROOT / 'android/gradlew'), '-p', str(ROOT / 'android'), '--no-daemon', ':app:assembleDebug')
    output = ROOT / 'android/app/build/outputs/apk/debug'
    metadata = json.loads((output / 'output-metadata.json').read_text())
    apk = output / metadata['elements'][0]['outputFile']
    print(f'APK: {apk}', flush=True)
    if args.build_only:
        return
    serial = select_device(sdk, args)
    adb = str(sdk / 'platform-tools/adb')
    deadline = time.monotonic() + 180
    while run(adb, '-s', serial, 'shell', 'getprop', 'sys.boot_completed', capture=True).strip() != '1':
        if time.monotonic() > deadline:
            raise ValueError('Device did not finish booting within 180 seconds.')
        time.sleep(2)  # Package installation must wait for Android to finish booting.
    run(adb, '-s', serial, 'install', '-r', str(apk))
    package = metadata['applicationId']
    component = run(adb, '-s', serial, 'shell', 'cmd', 'package', 'resolve-activity', '--brief', package, capture=True).splitlines()[-1]
    if '/' not in component:
        raise ValueError('No launcher activity found in the installed APK.')
    result = run(adb, '-s', serial, 'shell', 'am', 'start', '-W', '-S', '-n', component, capture=True)
    if 'Status: ok' not in result:
        raise ValueError('Android could not start the launcher activity: ' + result)
    print(f'Opened {package} on {serial}.', flush=True)


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        print(f'Android run failed: {error}', file=sys.stderr)
        sys.exit(1)
