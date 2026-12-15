# 0008 · iOS first for now; Android paused

- **Status:** Accepted
- **Date:** 2026-12-13
- **Supersedes:** the order in [0004](0004-ios-after-android.md)

## Context

ADR 0004 put Android first because most of the target population uses it. On 2026-12-13 the project owner decided to build the iOS app first and pause Android. The Rust core does not depend on the platform, so the order only changes which native layer is written first.

## Decision

The iOS app (container app + `NEPacketTunnelProvider`, [ADR 0009](0009-ios-local-dns-packet-tunnel.md)) is built now. Android work (issue [#5](https://github.com/proyecto-condor/condor-apps/issues/5), `android/`) is paused until the owner resumes it.

## Rejected alternatives

- **Keep Android first** (ADR 0004): the owner chose otherwise.
- **Both at once**: two native layers before either is validated on a device doubles the unvalidated surface.

## Consequences

- `condor-ffi` and `condor-adapters` are built for iOS first; their API stays platform-neutral so Kotlin can use the same UniFFI bindings later.
- The spec's iOS requirements (IO-1, IO-2) move ahead of the Android ones (AD-1 to AD-6), which keep their text.
- Most of the population in Colombia and Ecuador uses Android, so the reach of the first release is smaller.
