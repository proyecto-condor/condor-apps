# `condor-apps` architecture

Cóndor on the phone: a **Rust core** that decides and **thin native layers** (Kotlin and Swift) that only connect to the operating system ([ADR 0001](adr/0001-nucleo-rust-y-capas-nativas-delgadas.md)).

## Status as of 2026-12-13

| Part | State |
|---|---|
| `condor-domain`, `condor-dns` | Implemented and tested. |
| `condor-engine` | `check_domain`, `record_block`, `flush_signals` implemented; `sync_list` and the `ListSource`, `ListStore` and `SignatureVerifier` ports are not. |
| `condor-adapters`, `condor-ffi` | Empty crates, no code yet. |
| `android/`, `ios/` | Folder READMEs only. |

The diagram and the sections below describe the target design; the table above says what exists.

## Overview

```mermaid
flowchart TB
    subgraph Phone
        OS[Operating system] -->|DNS packets| SHELL[Native layer<br/>VpnService · PacketTunnel]
        SHELL -->|bytes| FFI[condor-ffi]
        FFI --> ENGINE[condor-engine<br/>use cases]
        ENGINE --> DOMAIN[condor-domain<br/>pure rules]
        ENGINE --> ADAPTERS[condor-adapters]
        FFI --> DNS[condor-dns]
        ADAPTERS --> DISK[(List on disk)]
    end
    ADAPTERS -->|signed delta| BE[condor-backend]
    ADAPTERS -->|anonymous signals| BE
```

## Core layers

| Crate | Responsibility | May depend on |
|---|---|---|
| `condor-domain` | Pure rules: normalize domains, look up the list, apply deltas | Nothing in the project |
| `condor-engine` | Use cases (`check_domain`, `sync_list`, `record_block`, `flush_signals`) and their ports (traits) | `condor-domain` |
| `condor-dns` | DNS protocol | Nothing in the project |
| `condor-adapters` | HTTP, disk, signature, clock | `condor-engine`, `condor-domain` |
| `condor-ffi` | Mobile *composition root* and API for Kotlin/Swift | Everything |

`condor-desktop` reuses the core ([ADR 0002](adr/0002-nucleo-rust-compartido.md)).

## Hot path: one DNS query

1. The system asks for `pagos-acueducto-bogota.com`.
2. The local VPN hands the packet to `handle_dns_packet`.
3. `condor-dns` parses it; `check_domain` normalizes, hashes and looks it up (in-memory binary search, goal < 1 µs).
4. If blocked: answer with the block page's IP and `record_block` stores the signal. If not: forward to the original DNS.

None of this does its own network IO or allocates more than needed: it is the code that runs on every query of the phone.

## Sync

- `sync_list` runs at startup, every 6 h and when the network returns.
- It verifies the Ed25519 signature before applying anything. If that fails, it keeps the previous list.
- The list is written atomically (temporary file + rename).

## Privacy by design

- The decision is made on the phone. No DNS query or URL is sent to any server.
- The only thing that leaves is the anonymous signal of a block: an 8-byte hash of the blocked domain and a rounded hour ([ADR 0005](adr/0005-senales-anonimas.md)).

The rules for writing code are in [`CLAUDE.md`](../CLAUDE.md).
