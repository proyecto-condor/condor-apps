# Android application

Executable Kotlin shell for issue #5 (AD-1/AD-2, incomplete). The Activity checks
network readiness and the real Rust core before requesting VPN consent. It shows
why startup is unavailable and can recheck, activate or stop the service. A core
load error never becomes a protected label.

`DnsVpnService` is a first IPv4/UDP DNS transport. It establishes only a /32 route
to its virtual DNS address, permits IPv6 traffic to bypass the tunnel, and binds
protected upstream sockets to the original network and its DNS servers in preference order.
A/AAAA queries both travel through the IPv4 virtual resolver; the upstream
resolver itself can be IPv4 or IPv6. Domain decisions remain in Rust. Network
loss, changed DNS configuration, private DNS, revoked consent, malformed packets,
unsupported transport and upstream timeout close the tunnel rather than retaining
an unusable route. Nothing logs DNS payloads, addresses or exception messages.

The foreground notification exists only while starting/active, with an explicit
stop action. All components share the private `:condor_mobile` process
(Android rejects hyphens in private manifest process names). A fresh
process starts inactive; active state is never restored from preferences.

**Activation remains blocked:** the production Rust constructor has no verified
list. Neither the Activity nor the service can inject an unsigned list. The real
permission/tunnel/notification flow cannot be accepted on-device until issue #3
supplies the verified-list adapter. The current APK can exercise readiness and
safe refusal, not live protection. The active state is published only after
`core.start()` and tunnel establishment succeed.

Limitations before AD-1/AD-3 completion: TCP DNS, IP options/fragments and other
unsupported packets currently close the tunnel (fail open). There is no TCP
session implementation, automatic reconnect or boot
receiver yet. Always-on is explicitly disabled so Android cannot offer a lockdown
configuration that contradicts this increment's fail-open behavior. Serial query
handling, memory, latency and battery still need real-device validation. A lost
request may need retry after the tunnel closes. HTTPS block pages and encrypted
DNS handled inside other apps remain separate limitations.

Android's [foreground service contract](https://developer.android.com/develop/background-work/services/fgs/service-types#system-exempted)
allows configured VPN apps to use `systemExempted`. The service checks VPN consent
before promoting itself. The manifest's narrow `ForegroundServicePermission`
lint exception covers that VPN eligibility path, which this lint version does
not model; no unrelated alarm permission is requested. Notification updates use
`startForeground`, so no extra notification permission is requested.

Run `./android/run --avd <name>` from the repository root to build, start an
emulator, install and launch. Use `--build-only` to produce the debug APK, or
`--serial <adb-serial>` to explicitly select an authorized connected device.
Android Studio can open `android/` and run the `app` module normally.

The debug APK is signed automatically with the local Android debug key. It is
for development, not a Play Store release. The signed-list adapter, full VPN acceptance, recovery and block page remain
separate work. Memory, battery and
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

Latest readiness validation on the API 35 emulator: active private DNS is reported
without starting a VPN, loss of all network connectivity shows the offline state,
and restoring the original network restores its readiness message. Network
settings were restored after the test. The active tunnel and consent-acceptance
paths have not been device-validated, because the verified-list dependency is
absent. Transport tests verify cancellation of a pending UDP receive and fallback to the
next original resolver when the first times out, within a shared two-second
receive budget. Invalid responses and socket preparation failures do not trigger
fallback. No public resolver is substituted.

Project priority remains iOS first (ADR 0008). This branch preserves the existing
Android prototype; it does not change that release decision.
