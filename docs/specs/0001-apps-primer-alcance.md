# Spec 0001 · `condor-apps` · Primer alcance

> **Estado:** borrador · **Arquitectura:** [architecture.md](../architecture.md) · **Contrato con el backend:** [spec del backend §3.5](https://github.com/proyecto-condor/condor-backend/blob/main/docs/specs/0001-backend-primer-alcance.md)

## 1. Objetivo

Una app que se instala en un minuto, pide un permiso y, sin que el usuario haga nada más, bloquea los sitios de phishing y las descargas maliciosas antes de que carguen.

## 2. Fuera de alcance

Cuentas, ajustes, estadísticas para el usuario, antivirus de archivos, bloqueo de anuncios, control parental, filtrado de rutas dentro de un dominio legítimo.

## 3. Requisitos del núcleo Rust

| ID | Requisito |
|---|---|
| CO-1 | `Domain` normaliza (minúsculas, punycode, sin punto final) y rechaza entradas inválidas. |
| CO-2 | `match_domain` revisa el dominio y sus padres (`a.b.falso.com` → `b.falso.com` → `falso.com`) y respeta la lista de excepciones. |
| CO-3 | Hash: primeros 8 bytes del SHA-256 del dominio normalizado; búsqueda binaria sobre un `Vec<u64>` ordenado. |
| CO-4 | `sync_list` pide el delta, verifica la firma Ed25519 y lo aplica; ante cualquier error conserva la lista anterior. |
| CO-5 | Señales: buffer local acotado, envío en lote; solo `{ hash, hour }`. |
| CO-6 | Sin pánicos en el camino caliente: todo error se convierte en "permitir y registrar". Un fallo de Cóndor nunca deja al usuario sin internet. |

## 4. Requisitos de Android

| ID | Requisito |
|---|---|
| AD-1 | `VpnService` local que captura solo DNS y reenvía lo permitido al DNS original. |
| AD-2 | Instalación: abrir → aceptar permiso de VPN → "Estás protegido". |
| AD-3 | Arranca con el teléfono y se recupera si el sistema lo mata. |
| AD-4 | Página de bloqueo: "Cóndor bloqueó este sitio porque suplanta a {marca}". |
| AD-5 | Android 8+; < 30 MB de RAM; sin consumo de batería perceptible en un equipo de gama baja. |
| AD-6 | Distribución: Play Store y APK firmado descargable. |

## 5. Requisitos de iOS (después de Android)

| ID | Requisito |
|---|---|
| IO-1 | Validar el mecanismo (extensión de red local) que bloquee sin enviar consultas a nuestro servidor. |
| IO-2 | Misma experiencia: una pantalla, un permiso. |

## 6. Criterios de aceptación

1. Con la app activa, abrir un dominio de prueba listado muestra la página de bloqueo; uno no listado carga normal.
2. Sin red al backend, la protección sigue con la última lista.
3. Una lista con firma inválida se rechaza.
4. Lo que sale del teléfono en una señal es solo `{ hash, hour }` (verificado con una prueba e2e).
5. Medido en un Android de gama baja: RAM < 30 MB y latencia DNS agregada < 5 ms.

## 7. Hitos

| Hito | Entregable |
|---|---|
| M1 · Núcleo | `condor-domain` + `condor-engine` con pruebas; CI con `fmt`, `clippy -D warnings`, `test`, `cargo deny`. |
| M2 · Sincronizar | Adaptadores y fixtures firmados; e2e contra backend falso. |
| M3 · Android | VPN local + pantalla única + página de bloqueo. |
| M4 · Beta cerrada | Familia y amigos del equipo; medición de batería y memoria. |
| M5 · iOS | Prototipo del mecanismo y decisión (ADR). |

## 8. Riesgos y preguntas abiertas

1. Otra VPN activa desplaza a Cóndor (Android solo permite una).
2. "DNS privado" estricto de Android salta el filtro.
3. Phishing alojado en rutas de dominios legítimos (`sites.google.com/...`, Drive) no se puede bloquear por DNS: se denuncia al proveedor.
4. Política de Google Play para apps con `VpnService`: justificar el uso como seguridad.
