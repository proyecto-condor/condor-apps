# 0001 · Rust core and thin native layers

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

The app runs on every DNS query of low-end phones. At the meeting on 7 Dec 2026 we agreed on Rust for the clients, for memory and CPU.

## Decision

All logic lives in Rust crates. Kotlin and Swift only connect to the system (VPN/network extension, permissions, one screen) and call the core through UniFFI.

## Rejected alternatives

- **Full Kotlin and Swift**: two implementations of the same logic that diverge.
- **Flutter / React Native**: they don't solve the networking part and add weight.

## Consequences

- A single tested implementation of the rules.
- The build chain (aar, xcframework) has to be maintained in CI.
