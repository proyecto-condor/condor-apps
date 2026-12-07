# `ios`

Capa nativa delgada en Swift. Toda la lógica vive en `crates/`.

| Carpeta | Qué va |
|---|---|
| [`App/`](App/) | App contenedora: una pantalla de estado y la activación del filtro. |
| [`PacketTunnel/`](PacketTunnel/) | Extensión `NEPacketTunnelProvider` que filtra DNS en el dispositivo. |

El mecanismo exacto está por validar (ver [ADR 0004](../docs/adr/0004-ios-despues-de-android.md)): Apple limita los filtros de contenido a dispositivos supervisados y no queremos enviar las consultas DNS a nuestro servidor.
