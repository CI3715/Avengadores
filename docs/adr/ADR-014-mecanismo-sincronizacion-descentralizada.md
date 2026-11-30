# ADR-014: Mecanismo de Sincronización Descentralizada del Libro Personal

* **Estado:** Aceptada
* **Fecha:** 2026-11-24
* **Decisores:** Equipo Avengadores

## Contexto
Para sincronizar el libro personal entre múltiples dispositivos del mismo usuario sin que el servidor central almacene sus datos (`INV-16`), se necesita un mecanismo descentralizado e idempotente.

## Decisión
Definir el puerto `TransporteSincronizacion` en `aplicacion` con dos adaptadores reales en `infraestructura`/`src-tauri`:
1. `TransporteCarpetaCompartida`: carpetas por dispositivo y escritura atómica (`.tmp` + renombre).
2. `TransporteGit`: repositorio remoto vía `git2` (`pull`, `commit`, `push`).

Los lotes viajan cifrados en formato `CCBK v1` (`ADR-013`) y se fusionan mediante unión CRDT Set-Union ordenada canónicamente (`timestamp -> dispositivo_origen -> id`).

## Alternativas consideradas
* **Sincronización vía servidor central:** Prohibida por `INV-16`.

## Consecuencias
* Convergencia determinista entre dispositivos sin exponer datos personales al servidor.
