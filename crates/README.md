# `crates` · núcleo Rust compartido

El cerebro de Cóndor en el dispositivo. Lo usan las apps móviles (vía `condor-ffi`) y la app de escritorio (`condor-desktop` lo consume como dependencia git). Ver [ADR 0002](../docs/adr/0002-nucleo-rust-compartido.md).

| Crate | Capa | Puede depender de |
|---|---|---|
| `condor-domain` | Reglas puras | Nada del proyecto. Sin IO, sin `async`, sin reloj real. |
| `condor-engine` | Casos de uso + puertos (traits) | `condor-domain` |
| `condor-dns` | Protocolo DNS (parsear y responder paquetes) | Nada del proyecto |
| `condor-adapters` | Implementaciones de los puertos (HTTP, archivos, firma, señales) | `condor-engine`, `condor-domain` |
| `condor-ffi` | *Composition root* móvil: arma adaptadores y expone una API mínima a Kotlin/Swift (UniFFI) | Todo |

La regla la hace cumplir una prueba del workspace que revisa las dependencias de cada `Cargo.toml`, no solo este README.
