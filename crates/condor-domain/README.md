# `condor-domain`

Reglas puras, deterministas y sin IO. Se prueban con valores planos.

## Hecho

- `Domain`: dominio normalizado (minúsculas, punycode, sin punto final). No se construye uno inválido.
- `DomainHash`: primeros 8 bytes del SHA-256 del dominio normalizado (DI-2).
- `ThreatList`: hashes de dominios bloqueados y de dominios oficiales (excepciones), ordenados para búsqueda binaria.
- `DomainError`: errores tipados (`InvalidDomain`, `VersionMismatch`, `VersionNotNewer`).
- `match_domain`: ¿este dominio o alguno de sus padres (`a.b.falso.com` → `falso.com`) está en la lista? Si cualquier nivel es un dominio oficial, se permite: un dominio oficial nunca se bloquea.

## Planeado

- Versión de la lista en `ThreatList` (llega con `ListDelta`).
- `ListDelta::apply`: aplica altas y bajas; rechaza un delta que no parte de la versión actual.
- `BlockSignal`: lo único que se reporta al bloquear (hash + hora redondeada). Sin URL, sin ID de dispositivo.
- `DomainError`: falta `BadSignature` y los demás errores de `ListDelta`.

Meta de rendimiento: `match_domain` en < 1 µs con la lista en memoria.
