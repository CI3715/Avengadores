# ADR-015: Cursor Secuencial y Log de Cambios Append-Only en Servidor

* **Estado:** Aceptada
* **Fecha:** 2026-11-18
* **Decisores:** Equipo Avengadores

## Contexto
Los dispositivos de un usuario necesitan descargar incrementalmente las cuotas de gastos de grupo que les corresponden (`RF-COM-10`, `INV-17`).

## Decisión
Implementar en `server_cc` la tabla `usuario_cambios` con una columna secuencial `posicion INTEGER NOT NULL` por usuario (`UNIQUE(usuario_id, posicion)`) y el endpoint paginado `GET /cambios?desde=<cursor>` en lotes de hasta 100 eventos.

## Alternativas consideradas
* **Filtrar por timestamp:** Descartada por posibles colisiones de reloj o eventos simultáneos.

## Consecuencias
* Descarga incremental determinista y reanudable desde cualquier cursor.
