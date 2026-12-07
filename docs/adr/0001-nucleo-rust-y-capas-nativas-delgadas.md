# 0001 · Núcleo en Rust y capas nativas delgadas

- **Estado:** Aceptada
- **Fecha:** 2026-12-07

## Contexto

La app corre en cada consulta DNS de teléfonos de gama baja. En la reunión del 7 dic 2026 se acordó Rust para los clientes, por memoria y CPU.

## Decisión

Toda la lógica vive en crates Rust. Kotlin y Swift solo conectan con el sistema (VPN/extensión de red, permisos, una pantalla) y llaman al núcleo vía UniFFI.

## Alternativas descartadas

- **Kotlin y Swift completos**: dos implementaciones de la misma lógica que divergen.
- **Flutter / React Native**: no resuelven la parte de red y agregan peso.

## Consecuencias

- Una sola implementación probada de las reglas.
- Hay que mantener la cadena de compilación (aar, xcframework) en CI.
