# `condor-engine`

Casos de uso: orquestan el dominio y los puertos. No deciden reglas; las preguntan a `condor-domain`.

## Casos planeados

| Caso | Qué hace |
|---|---|
| `check_domain` | Responde `Allow` o `Block { brand }` para un dominio. Es el camino caliente: sin IO. |
| `sync_list` | Pide el delta al servidor, verifica la firma, lo aplica y lo guarda. Si algo falla, sigue con la lista anterior. |
| `record_block` | Guarda la señal anónima en un buffer local. |
| `flush_signals` | Envía las señales en lote, con reintentos, cuando hay red. |

## Puertos (traits)

`ListSource`, `ListStore`, `SignatureVerifier`, `SignalSink`, `Clock`. Los define el caso de uso que los necesita; las implementaciones viven en `condor-adapters`.
