# `condor-domain`

Reglas puras, deterministas y sin IO. Se prueban con valores planos.

## Planeado

- `Domain`: dominio normalizado (minúsculas, punycode, sin punto final). No se construye uno inválido.
- `ThreatList`: conjunto de hashes de dominios bloqueados + versión.
- `match_domain`: ¿este dominio o alguno de sus padres (`a.b.falso.com` → `falso.com`) está en la lista? Respeta la lista de excepciones (dominios oficiales).
- `ListDelta::apply`: aplica altas y bajas; rechaza un delta que no parte de la versión actual.
- `BlockSignal`: lo único que se reporta al bloquear (hash + hora redondeada). Sin URL, sin ID de dispositivo.
- `DomainError`: errores tipados (`InvalidDomain`, `VersionMismatch`, `BadSignature`…).

Meta de rendimiento: `match_domain` en < 1 µs con la lista en memoria.
