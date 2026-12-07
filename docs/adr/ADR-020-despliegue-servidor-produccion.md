# ADR-020: Despliegue de `server_cc` en Producción (Render Free) y Pipeline de Releases

* **Estado:** Aceptada (sustituye a ADR-018)
* **Fecha:** 2026-12-07
* **Decisores:** Equipo Avengadores

## Contexto
La Entrega 10 requiere desplegar `server_cc` en un proveedor con nivel gratuito (`RES-04`) y HTTPS (`RNF-06`) sin agregar endpoints nuevos, hacer que los instaladores apunten a esa URL en lugar de `localhost`, y poder publicar actualizaciones de la aplicación cliente (`v1.0.1` sobre `v1.0.0`) en vivo conservando el libro local sin reiniciar innecesariamente el servidor. Además, el equipo definió que la aplicación es exclusivamente de escritorio (Windows y Linux), sin versión móvil.

## Decisión
* **Servidor (`server_cc`):** Desplegar en **Render** (Free Web Service mediante `server_cc/Dockerfile` multi-stage con HTTPS automático), manteniendo SQLite (`server_cc.db`) sin modificar `server_cc/src/db.rs` y **desactivando el Auto-Deploy** en Render para que las publicaciones de nuevas versiones del cliente en `main` no reinicien el servidor.
* **Configuración de URL en cliente:** Resolver la URL base en `cliente.rs` priorizando `SERVER_URL` en runtime (desarrollo/tests), luego `option_env!("SERVER_URL")` inyectado durante el build de Release en GitHub Actions, y solo como último recurso `http://127.0.0.1:3000`.
* **Releases de escritorio:** Generar `.msi` (Windows) y `.deb` (Linux) desde el mismo commit al publicar un tag `v*` mediante `.github/workflows/release.yml`, adjuntando `LICENSE`, `THIRD-PARTY-NOTICES` y `SHA256SUMS.txt`.

## Alternativas consideradas
* **Render + Litestream + bucket S3 (R2/B2) o migración a Postgres/Turso:** Descartadas para evitar dependencias externas o reescritura de `rusqlite` en la recta final de la Entrega 10, asumiendo la verificación previa de datos antes de la demostración y Auto-Deploy desactivado.
* **Incluir compilación móvil Android (`.apk`):** Descartada por decisión de alcance del equipo al estar la interfaz diseñada solo para escritorio/web.

## Consecuencias
* Cero cambios de lógica ni nuevos endpoints en `server_cc`.
* Requiere despertar el servicio en Render antes de la demostración si estuvo inactivo > 15 minutos (*cold start* del plan gratuito) y mantener Auto-Deploy desactivado durante la prueba de actualización del cliente.
