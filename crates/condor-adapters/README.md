# `condor-adapters`

Un módulo por puerto. Cada adaptador implementa exactamente un trait de `condor-engine`.

| Módulo | Implementa | Qué hace |
|---|---|---|
| `http_list_source` | `ListSource` | Descarga snapshots y deltas de `condor-backend`. |
| `file_list_store` | `ListStore` | Guarda la lista en disco de forma atómica (escribe y renombra). |
| `ed25519_verifier` | `SignatureVerifier` | Verifica la firma con la llave pública embebida en el binario. |
| `http_signal_sink` | `SignalSink` | Envía señales anónimas en lote. |
| `system_clock` | `Clock` | Reloj real. En pruebas se usa uno falso. |

Cada adaptador trae su doble falso en `fake.rs` para pruebas.
