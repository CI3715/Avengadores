# Manual del Desarrollador — Cuentas Claras

## 1. Arquitectura y Regla de Dependencia
El proyecto sigue **Arquitectura Hexagonal + Event Sourcing**:
- `crates/dominio`: Entidades, invariantes (`rust_decimal::Decimal`), `EventoLibro` y fusión CRDT. **Prohibido** importar `rusqlite`, `tauri`, `reqwest`, `tokio` o usar `f32`/`f64`.
- `crates/aplicacion`: Casos de uso y puertos (*traits*). Depende únicamente de `dominio`.
- `crates/infraestructura`: Implementaciones reales (`RepositorioSqlite`, `CifradorXChaCha20`, transportes) y adaptadores en memoria para pruebas.
- `server_cc`: API REST Axum aislada (`server_cc.db`), sin datos financieros personales (`INV-16`).
- `tauri-app/src/`: Interfaz React/TypeScript. Solo presenta datos y llama a `invoke()` hacia Rust.

## 2. Cómo Agregar un Nuevo Caso de Uso y Adaptador
1. Define o extiende las entidades/eventos en `crates/dominio/src/`.
2. Si necesitas I/O nuevo, declara el *trait* (puerto) en `crates/aplicacion/src/puertos/`.
3. Implementa el caso de uso en `crates/aplicacion/src/casos_de_uso/` y añade pruebas unitarias en `crates/aplicacion/tests/` usando implementaciones en memoria.
4. Implementa el adaptador real en `crates/infraestructura/src/` pasando las mismas pruebas de contrato que el adaptador de prueba.
5. Expón el comando `#[tauri::command]` en `tauri-app/src-tauri/src/lib.rs` devolviendo `Result<T, ErrorValidacionDto>`.

## 3. Flujo Obligatorio de Git, Calidad y Publicación
1. Crea tu rama desde `main` (`feat/e<N>-<nombre>-<modulo>` o `fix/<tema>`). **Nunca hagas commits directos a `main`.**
2. Verifica localmente antes de subir:
   ```bash
   cargo fmt --all -- --check
   cargo clippy -p dominio -p aplicacion -p infraestructura -p server_cc --all-targets -- -D warnings
   cargo test -p dominio -p aplicacion -p infraestructura -p server_cc
   ```
3. Abre un **Pull Request** en GitHub, solicita revisión (`Approve`) de otro integrante y fusiona con **Merge pull request**.
4. Para publicar una versión oficial, crea un tag `vX.Y.Z` tras pasar el CI en `main`.
