# ADR-002: Organización del Repositorio (Monorepo)

* **Estado:** Aceptada
* **Fecha:** 2026-10-04
* **Decisores:** Equipo Avengadores

## Contexto
El sistema consta de una aplicación cliente local-first (`tauri-app`) y un servidor colaborativo (`server_cc`) que deben mantener la misma licencia y fronteras claras (Guía Técnica Sección 2.1).

## Decisión
Organizar todo el proyecto en un **monorepo** bajo un único Cargo Workspace (`Cargo.toml` raíz) con:
* `crates/dominio`, `crates/aplicacion`, `crates/infraestructura` (núcleo compartido).
* `tauri-app/` (frontend React/TS + shell Tauri `src-tauri`).
* `server_cc/` (servidor Axum independiente).
* `docs/` (ADRs, C4, OpenAPI, deuda técnica y manuales).

## Alternativas consideradas
* **Dos repositorios separados (`app` y `servidor`):** Descartada porque duplicaría configuración de CI, licencias y sincronización manual de contratos.

## Consecuencias
* Un solo `cargo test --workspace` verifica todas las capas.
* Requiere disciplina de ramas y PRs para no mezclar cambios de módulos independientes.
