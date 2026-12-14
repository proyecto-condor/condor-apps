# `crates` · shared Rust core

Cóndor's on-device brain. The mobile apps use it (through `condor-ffi`) and the desktop app consumes it as a git dependency (`condor-desktop`). See [ADR 0002](../docs/adr/0002-nucleo-rust-compartido.md).

| Crate | Layer | May depend on | State (2026-12-13) |
|---|---|---|---|
| `condor-domain` | Pure rules | Nothing in the project. No IO, no `async`, no real clock. | Implemented |
| `condor-engine` | Use cases + ports (traits) | `condor-domain` | `check_domain`, `record_block`, `flush_signals`; `sync_list` pending |
| `condor-dns` | DNS protocol (parse queries, write answers) | Nothing in the project | Implemented |
| `condor-adapters` | Port implementations (HTTP, files, signature, signals) | `condor-engine`, `condor-domain` | Empty |
| `condor-ffi` | Mobile *composition root*: builds the adapters and exposes a minimal API to Kotlin/Swift (UniFFI) | Everything | Empty |

The rule is meant to be enforced by a workspace test that checks each `Cargo.toml`'s dependencies, not only this README. That test does not exist yet; today the rule is kept by review.
