# `condor-engine`

Use cases: they orchestrate the domain and the ports. They decide no rules; they ask `condor-domain`.

| Case | What it does | Status |
|---|---|---|
| `check_domain` | Answers `Allow` or `Block { listed }` for a name. The hot path: no IO. A name it cannot read is allowed. | Implemented |
| `record_block` | Keeps the anonymous signal in a bounded local buffer. | Implemented |
| `flush_signals` | Sends the signals in one batch; on failure they stay for the next call. The caller decides when. | Implemented |
| `contribute_visit` | With browsing contribution on: queues the registrable domain of an allowed name if `rare_domain` says so, and remembers it as sent. `stop_contributing` deletes the queue and that record. | Implemented |
| `submit_candidates` | Sends a source's queue in batches of 50 (at most 10 per call). Drops candidates too old to be accepted; a rejected batch (4xx) is dropped; on 429, 5xx or no network the rest waits. | Implemented |
| `classify_message` | Offline: a message is junk when one of its links is on the list. | Implemented (iOS SMS filter) |
| `sync_list` | Fetches the latest list and stores it if it is newer. On any failure the previous list stays. | Implemented for whole lists. Signature verification and deltas are not: the signed bytes are not defined yet ([#3](https://github.com/proyecto-condor/condor-apps/issues/3)). Today the only source is the list shipped with the app, so nothing is fetched over the network. |

## Ports (traits)

`Clock`, `SignalSink`, `ListSource`, `ListStore`, `CandidateQueue`, `SeenStore` and `CandidateSink` exist. `SignatureVerifier` comes with the network list source: no list may be fetched over the network without it (CO-4). The case that needs a port defines it; implementations live in `condor-adapters`.

## Open question

The block page names the impersonated brand (AD-4), but the list holds only hashes (DI-3), so `check_domain` returns the listed entry and no brand.
