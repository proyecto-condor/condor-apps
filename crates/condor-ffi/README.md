# `condor-ffi`

Puente con Kotlin y Swift (UniFFI) y *composition root* del móvil: el único crate que instancia adaptadores.

API expuesta, mínima a propósito:

- `start(config)` / `stop()`
- `handle_dns_packet(bytes) -> bytes`
- `sync_now()`
- `status() -> Status` (versión de la lista, última sincronización, bloqueos de hoy)

Si una función nueva no la necesita la UI de una sola pantalla, no entra.
