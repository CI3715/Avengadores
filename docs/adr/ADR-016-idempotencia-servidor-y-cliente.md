# ADR-016: Idempotencia en Dos Niveles y Transacción Local Atómica

* **Estado:** Aceptada
* **Fecha:** 2026-11-18
* **Decisores:** Equipo Avengadores

## Contexto
Las caídas de red o reintentos al registrar o descargar gastos de grupo no deben duplicar saldos (`RNF-17`, `INV-13`, `INV-15`).

## Decisión
* **Servidor:** Tabla `idempotencia_claves` asociada a `Idempotency-Key` y hash SHA-256 de la petición (`200 OK` ante reintento idéntico, `409 Conflict` ante payload distinto).
* **Cliente:** Derivación determinista `UUID v5` desde `evento_servidor_id` (`GastoDeGrupoAplicado`) y persistencia de movimientos + cursor en una misma transacción SQLite.

## Alternativas consideradas
* **Dedup solo en memoria:** Descartada porque se pierde al reiniciar el servidor o la app.

## Consecuencias
* Reintentos seguros incluso ante timeouts de red.
