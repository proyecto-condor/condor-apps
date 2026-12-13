# `condor-engine`

Use cases: they orchestrate the domain and the ports. They decide no rules; they ask `condor-domain`.

| Case | What it does | Status |
|---|---|---|
| `check_domain` | Answers `Allow` or `Block { listed }` for a name. The hot path: no IO. A name it cannot read is allowed. | Implemented |
| `record_block` | Keeps the anonymous signal in a bounded local buffer. | Implemented |
| `flush_signals` | Sends the signals in one batch; on failure they stay for the next call. The caller decides when. | Implemented |
| `sync_list` | Asks the server for the delta, verifies the signature, applies and stores it. On any failure the previous list stays. | Planned: the signed bytes are not defined yet |

## Ports (traits)

`Clock` and `SignalSink` exist; `ListSource`, `ListStore` and `SignatureVerifier` come with `sync_list`. The case that needs a port defines it; implementations live in `condor-adapters`.

## Open question

The block page names the impersonated brand (AD-4), but the list holds only hashes (DI-3), so `check_domain` returns the listed entry and no brand.
