# ADR-018: Estrategia de Despliegue del Servidor y Releases de Escritorio

* **Estado:** Sustituida por ADR-020
* **Fecha:** 2026-11-30
* **Decisores:** Equipo Avengadores

## Contexto
La Guía Técnica (Sección 4) establece que solo el servidor corre en máquina ajena y que los instaladores de la aplicación se publican mediante GitHub Releases.

## Decisión
* **Servidor (`server_cc`):** Despliegue automatizado tras fusión a `main` en **Render** (servicio web gratuito sin tarjeta obligatoria) con base de datos separada del cómputo (**Turso / libSQL** o **Neon**).
* **Aplicación (`tauri-app`):** Generación de instaladores (`.msi`, `.deb`, `.AppImage`, `.apk`) mediante GitHub Actions (`release.yml`) al crear un tag `v*`.

## Alternativas consideradas
* **Base SQLite efímera dentro del contenedor de Render:** Descartada porque el sistema de archivos efímero pierde datos al reiniciar el servicio.

## Consecuencias
* Separación clara entre cómputo y almacenamiento, y cero binarios compilados a mano para distribución.
