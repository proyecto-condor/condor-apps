# `condor-apps` architecture

Cóndor on the phone: a **Rust core** that decides and **thin native layers** (Kotlin and Swift) that only connect to the operating system ([ADR 0001](adr/0001-rust-core-and-thin-native-layers.md)).

## Status as of 2026-12-13

| Part | State |
|---|---|
| `condor-domain`, `condor-dns` | Implemented and tested. |
| `condor-engine` | `check_domain`, `record_block`, `flush_signals`, `sync_list` (whole lists), `contribute_visit`, `submit_candidates` and `classify_message` implemented. No signature verification yet: the signed bytes are undecided ([#3](https://github.com/proyecto-condor/condor-apps/issues/3)). |
| `condor-adapters` | File list store, bundled-file list source, local signal sink, candidate queue, seen store, HTTP candidate sink (`ureq`, platform TLS) and local candidate sink, system clock, each with a fake. No HTTP list source or signal sink: `condor-backend` has no list or signals endpoint yet. |
| `condor-ffi` | UniFFI API (`CondorCore`) and composition root; IP/UDP framing for the tunnel. |
| `ios/` | App + `PacketTunnel` + `MessageFilter` extensions. Built and UI-tested in the simulator in mock mode; not yet run on an iPhone ([ADR 0009](adr/0009-ios-local-dns-packet-tunnel.md)). |
| `android/` | Folder READMEs only; paused ([ADR 0008](adr/0008-ios-first-android-paused.md)). |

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
    ADAPTERS -.->|opt-in: rare domains| BE
```

## Core layers

| Crate | Responsibility | May depend on |
|---|---|---|
| `condor-domain` | Pure rules: normalize domains, look up the list, apply deltas | Nothing in the project |
| `condor-engine` | Use cases (`check_domain`, `sync_list`, `record_block`, `flush_signals`) and their ports (traits) | `condor-domain` |
| `condor-dns` | DNS protocol | Nothing in the project |
| `condor-adapters` | HTTP, disk, signature, clock | `condor-engine`, `condor-domain` |
| `condor-ffi` | Mobile *composition root* and API for Kotlin/Swift | Everything |

`condor-desktop` reuses the core ([ADR 0002](adr/0002-shared-rust-core.md)).

## Hot path: one DNS query

1. The system asks for `pagos-acueducto-bogota.com`.
2. The local VPN hands the packet to `handle_dns_packet`.
3. `condor-dns` parses it; `check_domain` normalizes, hashes and looks it up (in-memory binary search, goal < 1 µs).
4. If blocked: answer (`NXDOMAIN` on iOS, the block page's IP on Android) and `record_block` stores the signal. If not: forward to the upstream DNS (iOS: `1.1.1.1` for now, ADR 0009).

On iOS the extension hands the raw IP packet to `CondorCore.handle_dns_packet`; IP/UDP framing is done in Rust (`condor-ffi/src/datagram.rs`), so Swift only moves bytes.

None of this does its own network IO or allocates more than needed: it is the code that runs on every query of the phone.

## Sync

- `sync_list` runs at startup, every 6 h and when the network returns.
- It verifies the Ed25519 signature before applying anything. If that fails, it keeps the previous list.
- The list is written atomically (temporary file + rename).
- Today the only source is the list shipped with the app (`tests/fixtures/lists/test-list.txt`, `*.test` only), until `condor-backend` distributes signed lists. On iOS the tunnel syncs once at start.

## Contribution (opt-in, ADR 0010)

With "Enviar sitios nuevos para revisión" on, the filter hands every allowed name to `contribute_visit`: local names, popular registrable domains (bundled set, `data/popular-domains.bin`) and those already sent stay on the phone; the rest is queued as registrable domain + hour in the App Group (`candidates-browsing`, bounded). `sync_now` (hourly in the tunnel, off the packet path and outside the filter's lock) sends the queue to `POST /ingestion/submit-candidates`. Turning it off deletes the queue and the record of what was sent.

The SMS filter extension (`ios/MessageFilter`) only classifies, offline: `classify_message_text` extracts the links (defanged forms included) and answers Junk when one is listed. It sends and keeps nothing.

## Block experience (iOS)

The core keeps today's blocked names in memory (`Status.recent_blocks`, defanged) and decides when a block becomes a notification (`take_block_notice`). The tunnel posts it locally; the app shows the last block and today's list. Nothing of this leaves the phone or is written to disk.

## Mock mode (iOS)

Network Extensions do not run in the simulator. With `-CondorMocks YES` (Debug builds only) the app runs the core itself with a fake resolver and fake queries; see [`ios/README.md`](../ios/README.md#mock-mode).

## Privacy by design

- The decision is made on the phone. No DNS query or URL is sent to any server.
- Without the opt-in, the only thing that leaves is the anonymous signal of a block: an 8-byte hash of the blocked domain and a rounded hour ([ADR 0005](adr/0005-anonymous-signals.md)).
- With the opt-in, rare registrable domains and their hour, once each ([ADR 0010](adr/0010-opt-in-contribution-of-rare-domains-and-sms-links.md)).

The rules for writing code are in [`CLAUDE.md`](../CLAUDE.md).
