# Arquitectura de `condor-apps`

Cóndor en el teléfono: un **núcleo Rust** que decide y **capas nativas delgadas** (Kotlin y Swift) que solo conectan con el sistema operativo ([ADR 0001](adr/0001-nucleo-rust-y-capas-nativas-delgadas.md)).

## Vista general

```mermaid
flowchart TB
    subgraph Teléfono
        OS[Sistema operativo] -->|paquetes DNS| SHELL[Capa nativa<br/>VpnService · PacketTunnel]
        SHELL -->|bytes| FFI[condor-ffi]
        FFI --> ENGINE[condor-engine<br/>casos de uso]
        ENGINE --> DOMAIN[condor-domain<br/>reglas puras]
        ENGINE --> ADAPTERS[condor-adapters]
        FFI --> DNS[condor-dns]
        ADAPTERS --> DISK[(Lista en disco)]
    end
    ADAPTERS -->|delta firmado| BE[condor-backend]
    ADAPTERS -->|señales anónimas| BE
```

## Capas del núcleo

| Crate | Responsabilidad | Puede depender de |
|---|---|---|
| `condor-domain` | Reglas puras: normalizar dominios, buscar en la lista, aplicar deltas | Nada del proyecto |
| `condor-engine` | Casos de uso (`check_domain`, `sync_list`, `record_block`, `flush_signals`) y sus puertos (traits) | `condor-domain` |
| `condor-dns` | Protocolo DNS | Nada del proyecto |
| `condor-adapters` | HTTP, disco, firma, reloj | `condor-engine`, `condor-domain` |
| `condor-ffi` | *Composition root* móvil y API para Kotlin/Swift | Todo |

El núcleo lo reutiliza `condor-desktop` ([ADR 0002](adr/0002-nucleo-rust-compartido.md)).

## Camino caliente: una consulta DNS

1. El sistema pide `pagos-acueducto-bogota.com`.
2. La VPN local entrega el paquete a `handle_dns_packet`.
3. `condor-dns` lo parsea; `check_domain` normaliza, calcula el hash y lo busca (búsqueda binaria en memoria, < 1 µs).
4. Si está bloqueado: respuesta con la IP de la página de bloqueo y `record_block` guarda la señal. Si no: se reenvía al DNS original.

Nada de esto hace IO de red propio ni asigna memoria de más: es el código que corre en cada consulta del teléfono.

## Sincronización

- `sync_list` corre al arrancar, cada 6 h y cuando vuelve la red.
- Verifica la firma Ed25519 antes de aplicar nada. Si falla, conserva la lista anterior.
- La lista se escribe de forma atómica (archivo temporal + renombrar).

## Privacidad por diseño

- La decisión se toma en el teléfono. No se envía ninguna consulta DNS ni URL a ningún servidor.
- Lo único que sale es la señal anónima de un bloqueo: hash de 8 bytes del dominio bloqueado y hora redondeada ([ADR 0005](adr/0005-senales-anonimas.md)).

Las reglas para escribir código están en [`CLAUDE.md`](../CLAUDE.md).
