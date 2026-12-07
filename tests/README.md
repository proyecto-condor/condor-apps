# `tests`

Las pruebas unitarias viven en cada crate (`#[cfg(test)]` o `tests/` del crate). Aquí va lo que cruza crates:

| Carpeta | Qué va |
|---|---|
| [`fixtures/`](fixtures/) | Listas firmadas con una llave de prueba, deltas válidos e inválidos, paquetes DNS grabados. |
| [`e2e/`](e2e/) | Flujo completo contra un servidor falso: sincronizar → bloquear → reportar señal. |
