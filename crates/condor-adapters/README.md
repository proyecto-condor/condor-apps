# `condor-adapters`

Status: **empty crate, nothing implemented yet** (tracked in [#3](https://github.com/proyecto-condor/condor-apps/issues/3)). The table is the planned design.

One module per port. Each adapter implements exactly one `condor-engine` trait.

| Module | Implements | What it does |
|---|---|---|
| `http_list_source` | `ListSource` | Downloads snapshots and deltas from `condor-backend`. |
| `file_list_store` | `ListStore` | Stores the list on disk atomically (write, then rename). |
| `ed25519_verifier` | `SignatureVerifier` | Verifies the signature with the public key embedded in the binary. |
| `http_signal_sink` | `SignalSink` | Sends anonymous signals in a batch. |
| `system_clock` | `Clock` | The real clock. Tests use a fake one. |

Each adapter ships its fake double in `fake.rs` for tests.
