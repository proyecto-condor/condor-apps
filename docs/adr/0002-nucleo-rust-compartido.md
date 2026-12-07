# 0002 · El núcleo Rust vive aquí y lo comparte el escritorio

- **Estado:** Propuesta
- **Fecha:** 2026-12-07

## Contexto

Móvil y escritorio deciden exactamente igual qué bloquear. Duplicar ese código sería la forma más rápida de tener un teléfono que bloquea y un computador que no.

## Decisión

`condor-domain`, `condor-engine`, `condor-dns` y `condor-adapters` viven en `condor-apps/crates/`. `condor-desktop` los consume como dependencia git fijada a un tag. Si el núcleo crece o lo usan terceros, se extrae a un repositorio `condor-core`.

## Alternativas descartadas

- **Repositorio `condor-core` desde el día uno**: más limpio, pero un repo más que coordinar antes de tener código.
- **Copiar el código**: diverge.

## Consecuencias

- Un cambio del núcleo que rompe al escritorio se detecta en el CI del escritorio al subir el tag.
- Versionar el núcleo con tags `core-vX.Y.Z`.
