# 0005 · Señales anónimas: solo hash y hora

- **Estado:** Propuesta
- **Fecha:** 2026-12-07

## Contexto

Las señales de bloqueo alimentan la detección y las denuncias, pero Cóndor promete que la navegación del usuario no sale del teléfono.

## Decisión

Una señal es `{ hash, hour }`: hash de 8 bytes de un dominio **que ya está en la lista** y la hora redondeada. Sin ID de dispositivo, sin URL, sin contador por usuario. Se envían en lote. El servidor no guarda la IP.

## Alternativas descartadas

- **Enviar el dominio**: no agrega información (el servidor ya conoce la lista) y aumenta el riesgo.
- **No enviar nada**: perdemos la señal de qué amenazas están activas.

## Consecuencias

- No se puede reconstruir el comportamiento de un usuario.
- Activada por defecto y explicada en la política de privacidad (pendiente de confirmar en la spec general).
