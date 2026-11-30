# ADR-004: Contextos y Frontera Aplicación / Servidor (INV-16)

* **Estado:** Aceptada
* **Fecha:** 2026-11-02
* **Decisores:** Equipo Avengadores

## Contexto
El sistema combina finanzas personales privadas con gastos compartidos en grupo. El invariante `INV-16` prohíbe que el servidor conozca cuentas, movimientos, saldos, tasas o categorías personales.

## Decisión
Separar estrictamente dos contextos:
1. **Libro Personal (Local-First):** Vive únicamente en el dispositivo (`cuentas_claras.db` vía `crates/*` y `tauri-app`). Funciona 100% offline.
2. **Servidor Colaborativo (`server_cc`):** Solo gestiona usuarios, sesiones JWT, amistades, grupos, divisiones de gastos compartidos y un log de cambios por cursor (`server_cc.db`).

La interfaz React/TS no habla directamente con la base de datos ni contiene reglas de negocio: toda operación pasa por `invoke()` hacia `src-tauri`.

## Alternativas consideradas
* **Sincronizar el libro personal en el servidor central:** Rechazada por violar `INV-16` y `RNF-01`.

## Consecuencias
* Privacidad garantizada por diseño.
* La sincronización multi-dispositivo del libro personal se resuelve de forma descentralizada (ver ADR-014).
