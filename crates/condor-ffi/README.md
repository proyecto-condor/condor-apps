# `condor-ffi`

Status: **empty crate, nothing implemented yet** (tracked in [#5](https://github.com/proyecto-condor/condor-apps/issues/5)). The API below is the planned design.

Bridge to Kotlin and Swift (UniFFI) and the mobile *composition root*: the only crate that instantiates adapters.

Exposed API, minimal on purpose:

- `start(config)` / `stop()`
- `handle_dns_packet(bytes) -> bytes`
- `sync_now()`
- `status() -> Status` (list version, last sync, blocks today)

If a new function isn't needed by the single-screen UI, it doesn't go in.
