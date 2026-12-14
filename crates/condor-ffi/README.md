# `condor-ffi`

The mobile *composition root* and the API that Swift (and later Kotlin) call through [UniFFI](https://mozilla.github.io/uniffi-rs/). It is the only crate that names concrete adapters.

## API

One object, `CondorCore`, per process (the iOS tunnel's, or the app's own in mock mode):

| Call | What it does |
|---|---|
| `CondorCore.start(config)` | Builds the core with the real adapters. Fails only on a config without paths. |
| `handle_dns_packet(packet) -> DnsAction` | The hot path. Takes one raw IP packet read from the tunnel. `Reply { packet }`: write it back, the answer is ready (a blocked name gets `NXDOMAIN`). `Forward { query }`: send the DNS payload to the network's resolver. `Ignore`: not a UDP datagram. Never panics; anything unreadable is forwarded. |
| `relay_answer(query_packet, answer) -> packet?` | Wraps the resolver's answer in IP/UDP to go back to whoever asked. |
| `sync_now()` | Loads the kept list if none is in use, fetches a newer one and delivers pending signals. An error is only for the log: filtering goes on with the best list available. |
| `status() -> Status` | List version, last successful sync, sites blocked today (local day). |
| `stop()` | From then on every query is forwarded untouched. |

`CoreConfig` carries the list path (the App Group), the shipped list's path, the UTC offset and the `Resolver`: `Upstream` (the native layer forwards allowed queries) or `Fake` (mock mode: the core answers them itself with `192.0.2.1`, an RFC 5737 documentation address, so nothing touches the network).

If a new function isn't needed by the single-screen UI or the tunnel, it doesn't go in.

## Inside

| File | Responsibility |
|---|---|
| `condor_core.rs` | The exported object; names the adapters. |
| `filter.rs` | The filter over its ports (generic, so tests use the adapters' fakes): one packet in, one action out. |
| `datagram.rs` | IPv4/IPv6 + UDP framing: read the DNS payload, build the reply with valid checksums. `condor-dns` stays DNS-only. |
| `config.rs`, `error.rs` | What crosses the bridge. |

`#![allow(unsafe_code)]` is set here only because UniFFI's generated scaffolding is `unsafe extern "C"`; the crate writes no unsafe code of its own.

## Bindings

`tools/build-ios-xcframework.sh` builds the static library for `aarch64-apple-ios` and `aarch64-apple-ios-sim`, runs the `uniffi-bindgen` binary of this crate (feature `bindgen`) and writes `ios/CondorCore.xcframework` and `ios/Generated/CondorCore.swift`. Neither is committed.

## Memory

`examples/list_memory.rs` loads a synthetic list through the real core (file source, file store). Peak memory footprint on macOS arm64, release build, measured with `/usr/bin/time -l` on 2026-12-13:

| Entries | Peak footprint |
|---:|---:|
| 0 | 1.2 MB |
| 100,000 | 2.2 MB |
| 500,000 | 7.5 MB |
| 1,000,000 | 11.5 MB |

The iOS packet tunnel limit is about 50 MB. This measures the core alone, not the Swift extension around it; the extension on a real iPhone is not measured yet ([#8](https://github.com/proyecto-condor/condor-apps/issues/8)).
