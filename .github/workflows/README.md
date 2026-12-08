# `.github/workflows`

Integración continua en GitHub Actions. El repositorio es público, así que no consume minutos.

| Workflow | Cuándo corre | Qué revisa |
|---|---|---|
| [`rust.yml`](rust.yml) | PR y push a `main` que tocan Rust (`crates/`, `tests/`, `Cargo.*`, `deny.toml`) | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` y `cargo deny check` |
| [`security.yml`](security.yml) | Todo PR y push a `main` | Secretos en el historial con gitleaks |
| [`security.yml`](security.yml) | Lunes a las 11:17 UTC y a mano | Vulnerabilidades nuevas en dependencias (`cargo deny check advisories`) |

## Reglas

- Cada action se fija por el SHA del commit, con la versión en un comentario. Nunca `@v4` ni `@main`.
- Permisos mínimos: `contents: read`, sin credenciales persistidas en el checkout.
- Lo que corre en CI se puede correr igual en local; el comando de "terminado" está en `CLAUDE.md`.
- El benchmark no corre aquí: los runners compartidos dan tiempos que no sirven para comparar.
