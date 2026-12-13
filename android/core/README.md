# Rust core Android library

Packages generated UniFFI Kotlin and release native libraries for `arm64-v8a`,
`armeabi-v7a` and `x86_64`. The generated sources and binaries are build outputs,
not checked-in sources. JNA loads the native library; applications consuming this
module also need its JNA runtime dependency (a standalone AAR does not bundle it).
AndroidX annotations describe the generated API requirements. Consumer rules
preserve the JNA reflection interface when an application enables shrinking.
Device and minified-APK validation are still required before distribution.

The JVM boundary tests load the actual host Rust library, checking state, typed
errors and packet results across UniFFI. Rust tests cover blocking using private
fixtures. Neither test suite proves device VPN operation or the memory target.
See the parent README for prerequisites and commands. No production list or VPN
service is supplied by this module.
