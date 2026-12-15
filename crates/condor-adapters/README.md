# `condor-adapters`

Implementations of the `condor-engine` ports. One module per port; each adapter implements exactly one trait and ships its fake in `fake.rs` for tests. Only `condor-ffi` (the composition root) names them.

| Module | Implements | What it does | Fake |
|---|---|---|---|
| `file_list_store` | `ListStore` | Keeps the list in one file. A save writes a temporary file, syncs it and renames it over the old one, so a crash never leaves half a list. | `MemoryListStore` |
| `file_list_source` | `ListSource` | Reads the published list from a file shipped with the app. | `FixedListSource` |
| `local_signal_sink` | `SignalSink` | Keeps delivered signals on the device (counts them) and sends nothing. | `OfflineSignalSink` |
| `file_candidate_queue` | `CandidateQueue` | One file per source in the shared folder (`candidates-browsing`), one candidate per line, at most 500 (oldest dropped). Each change holds a lock on `candidates.lock` and replaces the file whole. | `BrokenCandidateQueue` |
| `file_seen_store` | `SeenStore` | The hashes of the domains already sent, at most 4,096 (32 KB), in `seen-domains`. | `MemorySeenStore` |
| `http_candidate_sink` | `CandidateSink` | `POST {base}/ingestion/submit-candidates` on `condor-backend` with `ureq` and the platform's TLS (Security.framework on Apple). Writes exactly `source`, `items[].domain`, `items[].url` (SMS only) and `items[].hour` (`2026-12-13T14:00:00Z`). 2xx: reads `data.accepted`; 429, 5xx or no network: try later; other 4xx: rejected. Logs nothing. | `ScriptedCandidateSink` |
| `local_candidate_sink` | `CandidateSink` | Mock mode: accepts and counts, sends nothing. | `OfflineCandidateSink` |
| `system_clock` | `Clock` | The real clock, in Unix seconds. | `FixedClock` |

`list_file` is the on-disk format the store and the source share: a `condor-list 1` header, `version`, `published`, then one `block <hash>` or `except <hash>` per line (16 hex digits of the big-endian `u64`, CO-3). `#` starts a comment.

## Not built yet, and why

- **HTTP list source and Ed25519 verifier**: `condor-backend` does not distribute signed lists yet, and which bytes are signed is still open ([#3](https://github.com/proyecto-condor/condor-apps/issues/3)). Until then the apps ship [`tests/fixtures/lists/test-list.txt`](../../tests/fixtures/lists/test-list.txt), which holds only reserved `*.test` domains.
- **HTTP signal sink**: `condor-backend` has no signals endpoint yet. `local_signal_sink` takes its place, so nothing leaves the device.

HTTP candidate submission is a default `http` feature, enabled for iOS. The
Android prototype builds with `--no-default-features`: it does not submit
candidates and cannot cross-link the desktop OpenSSL dependency of native TLS.
A build without HTTP rejects `Submission::Http` configuration explicitly; it
never downgrades transport or silently queues an enabled HTTP submission.
