# 0004 · iOS after Android

- **Status:** Superseded by [0008](0008-ios-first-android-paused.md) (order only; the mechanism is in [0009](0009-ios-local-dns-packet-tunnel.md))
- **Date:** 2026-12-07

## Context

Most of the target population in Colombia and Ecuador uses Android. On iOS, Apple restricts content filters to supervised devices and the viable options (local packet tunnel) need validation.

## Decision

First scope: Android. iOS starts with a prototype of the mechanism and its own ADR before the app is built.

## Consequences

- We reach the majority sooner.
- The Rust core is already ready for iOS; only the native layer is missing.
