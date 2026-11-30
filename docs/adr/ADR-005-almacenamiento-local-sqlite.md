# ADR-005: Almacenamiento Local Embebido con SQLite

* **Estado:** Aceptada
* **Fecha:** 2026-10-12
* **Decisores:** Equipo Avengadores

## Contexto
La aplicación de escritorio y móvil requiere almacenamiento persistente sin instalar motores externos (`RES-05`, `RNF-12`).

## Decisión
Usar **SQLite** embebido mediante `rusqlite` con la feature `bundled` (compilación estática en el binario), almacenando la base local en `app_data_dir()` bajo el archivo `cuentas_claras.db`.

## Alternativas consideradas
* **Archivos JSON planos:** Descartada por falta de transacciones ACID ante cierres abruptos.
* **Postgres/MySQL local:** Rechazada por exigir instalación externa al usuario final.

## Consecuencias
* Cero configuración para el usuario y autonomía offline total.
* Transacciones atómicas ACID para importaciones y sincronización.
