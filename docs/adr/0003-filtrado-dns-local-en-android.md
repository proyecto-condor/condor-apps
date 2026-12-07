# 0003 · Filtrado DNS local con VpnService en Android

- **Estado:** Propuesta
- **Fecha:** 2026-12-07

## Contexto

Necesitamos bloquear sitios en todo el teléfono (navegadores, WhatsApp, apps) sin root y sin mandar el tráfico a un servidor.

## Decisión

Un `VpnService` local que solo intercepta DNS: las consultas pasan por el núcleo y las permitidas se reenvían al DNS original. El resto del tráfico no pasa por la VPN.

## Alternativas descartadas

- **DNS privado apuntando a un servidor de Cóndor**: veríamos todas las consultas del usuario; viola la privacidad.
- **Servicio de accesibilidad leyendo URLs**: invasivo y frágil; Google lo restringe.
- **VPN completa de todo el tráfico**: más batería y riesgo, sin beneficio.

## Consecuencias

- Choca con otras VPN activas.
- No ve rutas dentro de un dominio (solo dominios).
