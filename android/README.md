# `android`

Capa nativa delgada en Kotlin. Toda la lógica vive en `crates/`.

| Carpeta | Qué va |
|---|---|
| [`app/`](app/) | La única pantalla ("Estás protegido"), el permiso de VPN y la página de bloqueo. |
| [`vpn/`](vpn/) | `VpnService` local: captura solo el tráfico DNS y se lo pasa al núcleo. El resto del tráfico no se toca ni sale del teléfono. |

Objetivos: Android 8+ y gama baja; < 30 MB de RAM; impacto de batería imperceptible.
