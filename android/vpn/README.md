# `android/vpn`

`VpnService` que configura un DNS virtual, lee los paquetes DNS, los pasa a `condor-ffi::handle_dns_packet` y reenvía las consultas permitidas al DNS original.

Riesgos conocidos: choca con otra VPN activa; el "DNS privado" estricto de Android puede saltarse el filtro. Ver la spec.
