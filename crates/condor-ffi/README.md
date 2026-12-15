# `condor-ffi`

The mobile *composition root* and the API that Swift (and later Kotlin) call through [UniFFI](https://mozilla.github.io/uniffi-rs/). It is the only crate that names concrete adapters.

## API

One object, `CondorCore`, per process (the iOS tunnel's, or the app's own in mock mode):

| Call | What it does |
|---|---|
| `CondorCore.start(config)` | Builds the core with the real adapters. Fails only on a config without paths. |
| `handle_dns_packet(packet) -> DnsAction` | The hot path. Takes one raw IP packet read from the tunnel. `Reply { packet }`: write it back, the answer is ready (a blocked name gets `NXDOMAIN`). `Forward { query }`: send the DNS payload to the network's resolver. `Ignore`: not a UDP datagram. Never panics; anything unreadable is forwarded. |
| `relay_answer(query_packet, answer) -> packet?` | Wraps the resolver's answer in IP/UDP to go back to whoever asked. |
| `sync_now()` | Loads the kept list if none is in use, fetches a newer one, delivers pending signals and, with browsing contribution on, sends the waiting candidates (outside the filter's lock, so DNS never waits for the network). An error is only for the log: filtering goes on with the best list available. |
| `set_contribution(browsing)` | The person's opt-in ([ADR 0010](../../docs/adr/0010-opt-in-contribution-of-rare-domains-and-sms-links.md)). On loads the popular-domains file (fails without it: contribution never runs without the popular set). Off deletes the queue and the record of what was sent. |
| `status() -> Status` | List version, last successful sync, sites blocked today (local day). |
| `take_block_notice() -> String?` | The blocked site to notify the person about now, defanged (`login[.]pagos-banco[.]test`): once per site per 10 minutes, at most one every 30 seconds, the latest of a burst wins. The tunnel calls it after each batch of packets and posts a local notification. |
| `stop()` | From then on every query is forwarded untouched. |
| `forget_browsing_contribution(shared_folder)` | For the app when the tunnel is not running: deletes the browsing queue and the record of what was sent. |
| `classify_message_text(list_path, source_path, text) -> MessageVerdict` | The SMS filter: `Junk` when a link in the text is on the list (the tunnel's kept list, or the shipped one). Offline; keeps nothing. |

`CoreConfig` carries the list path (the App Group), the shipped list's path, the UTC offset, the `Resolver`: `Upstream` (the native layer forwards allowed queries) or `Fake` (mock mode: the core answers them itself with `192.0.2.1`, an RFC 5737 documentation address, so nothing touches the network), the shared folder where candidates wait, the popular-domains file, the opt-in, and the `Submission`: `Http { base_url }` (`condor-backend`), `Local` (mock mode: counted, never sent; the HTTP sink is not even built) or `Off` (no endpoint in the build: candidates wait in their bounded queue).

`Status` adds `candidates_sent`: how many the server (or mock mode's local sink) accepted since the core started; and `recent_blocks`: today's blocked sites (at most 50, newest first), defanged, with their time. They are the names the phone asked for and that were on the list; they live in the core's memory only, are never written to disk or sent, and are forgotten at local midnight.

If a new function isn't needed by the single-screen UI or the tunnel, it doesn't go in.

## Inside

| File | Responsibility |
|---|---|
| `condor_core.rs` | The exported object; names the adapters. |
| `contribution.rs` | Browsing contribution inside the filter: on only with the popular set; a failure is kept for the next sync to report. |
| `uploader.rs` | Sends the queue, under its own lock. |
| `message_filter.rs` | The SMS filter's one call. |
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

With browsing contribution on, the popular-domains set adds 4.0 MB (`list_memory N contribute`):

| Entries | Contribution off | Contribution on |
|---:|---:|---:|
| 0 | 1.7 MB | 5.8 MB |
| 100,000 | 2.7 MB | 6.7 MB |
| 1,000,000 | 12.0 MB | 16.0 MB |

The iOS packet tunnel limit is about 50 MB. This measures the core alone, not the Swift extension around it; the extension on a real iPhone is not measured yet ([#8](https://github.com/proyecto-condor/condor-apps/issues/8)).

## Android prototype boundary

The existing Android `MobileCore` API consumes DNS payloads and keeps activation
blocked until a verified-list adapter is integrated. Its `PacketAction` and
`CoreStatus` types remain distinct from the iOS `CondorCore` datagram API.
The Android boundary does not load the iOS development list or enable
contributions. Tests keep its no-verified-list gate enforced. Both APIs are
exported by the same library; packaging supports static iOS and shared Android
libraries and both Swift and Kotlin bindings. Consolidating the Android caller
onto `CondorCore` requires verified-list integration, outside this conflict fix.

HTTP candidate submission is a default `http` feature, enabled for iOS. The
Android prototype builds with `--no-default-features`: it does not submit
candidates and cannot cross-link the desktop OpenSSL dependency of native TLS.
A build without HTTP rejects `Submission::Http` configuration explicitly; it
never downgrades transport or silently queues an enabled HTTP submission.
