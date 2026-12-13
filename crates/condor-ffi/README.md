# `condor-ffi`

Mobile composition boundary and UniFFI interface for Kotlin and Swift. Domain
matching stays in `condor-engine`; DNS wire handling stays in `condor-dns`.

`MobileCore` exposes `start`, `stop`, `status` and `handle_dns_packet`.
Packets contain DNS payloads only, without IP or UDP headers. `Forward` tells the
caller to reuse the original request; `Respond` contains a local NXDOMAIN answer.
Inactive, malformed or unavailable handling fails open. Diagnostic formatting in
Rust never includes response bytes; native callers must never log packet objects.

The production constructor has no verified list and rejects `start` with
`NoVerifiedList`. Only Rust tests inject fixtures. This is an integration increment
for Android issue #5, not a functioning protection service. The signed-list
adapter and contract from issue #3 must be implemented before enabling it.
There is no FFI API to inject unsigned lists. List synchronization, signal recording,
protection counters and custom block-page responses remain unimplemented.

UniFFI 0.33.0 generates bindings from the exported Rust types; do not hand-edit
its generated Kotlin. `bindgen` enables the build-time generator binary only.
Android builds and native boundary tests are documented in `android/README.md`.

## Third-party source and notices

UniFFI 0.33.0 is used unmodified under MPL-2.0. Its source and license are
available at <https://github.com/mozilla/uniffi-rs/tree/v0.33.0>. The narrowly
scoped license exceptions in `deny.toml` cover UniFFI and its host generator's
`target-lexicon` dependency. Preserve their notices and source availability when
distributing an app. Full application third-party notices must be included in
the release packaging; this repository does not publish an APK yet.
