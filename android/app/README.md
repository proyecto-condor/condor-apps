# Android application

Executable Kotlin shell for issue #5 (the first part of AD-2). One native Activity
loads the actual UniFFI core and shows a truthful inactive state. There is no VPN
service, consent request, account, network request or protection claim. Core load
errors show a local error message without logging browsing data.

Run `./android/run --avd <name>` from the repository root to build, start an
emulator, install and launch. Use `--build-only` to produce the debug APK, or
`--serial <adb-serial>` to explicitly select an authorized connected device.
Android Studio can open `android/` and run the `app` module normally.

The debug APK is signed automatically with the local Android debug key. It is
for development, not a Play Store release. The production VPN, signed-list
adapter, onboarding and block page remain separate work. Memory, battery and
Android 8 device acceptance are not established by the launcher alone.

The UI uses platform widgets, system type, a white reading surface and the
unmodified wordmark/mark from `condor-web/brands/logo` at commit `8228f87`.
All visitor-facing text lives in `res/values/strings.xml`. No Flutter, React Native,
Compose or new UI runtime dependency is added.

Validation: the debug APK was installed and launched on Pixel 6 Pro API 35,
including a second install/restart through `android/run`. Phone and wide-window
layouts were inspected; lint and the existing native boundary tests pass locally.
AGP can report that JNA's prebuilt `libjnidispatch.so` is packaged without another
strip pass; the library loads successfully on the tested emulator. This is not
a signed production release or a memory/battery acceptance test.
