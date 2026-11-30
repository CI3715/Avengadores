# ADR-006: Libro de Eventos Inmutable (Event Sourcing) y Correcciones Delta

* **Estado:** Aceptada
* **Fecha:** 2026-10-19
* **Decisores:** Equipo Avengadores

## Contexto
Los movimientos y tasas históricas no pueden borrarse ni sobrescribirse (`INV-04`), y aplicar dos veces un mismo evento debe ser idempotente (`INV-13`).

## Decisión
Modelar el libro personal como una secuencia append-only de `EventoLibro` persistida en `eventos_libro` con `id TEXT PRIMARY KEY` y `ON CONFLICT(id) DO NOTHING`.
* Las correcciones emiten `MovimientoCorregido` con un `monto_ajuste` delta diferencial sin alterar `MovimientoRegistrado`.
* La anulación de tasas emite `TasaEliminada` sin ejecutar `DELETE` ni `UPDATE`.

## Alternativas consideradas
* **CRUD tradicional con `UPDATE`/`DELETE`:** Rechazada por romper `INV-04` e impedir la fusión determinista entre dispositivos.

## Consecuencias
* Historial auditable completo y fusión CRDT simplificada.
* Requiere proyectar los eventos en orden canónico para calcular saldos e informes.
