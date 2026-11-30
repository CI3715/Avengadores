# ADR-009: Resolución de Tasas de Cambio, Inversa Pura y Tasa Faltante

* **Estado:** Aceptada
* **Fecha:** 2026-10-26
* **Decisores:** Equipo Avengadores

## Contexto
Para consolidar patrimonio y valorar gastos en moneda base sin inventar conversiones (`INV-02`), se requiere una regla determinista cuando existen múltiples tasas o falta un par.

## Decisión
En `HistorialTasas`:
1. Se selecciona la tasa activa con `fecha <= fecha_consulta` más reciente (desempate por timestamp UTC).
2. Si no hay tasa directa `origen -> destino`, se usa la inversa pura `1 / tasa` de `destino -> origen`, sin triangular por terceras monedas.
3. Si falta una tasa, el total consolidado se retorna como `None` e informa explícitamente el par faltante.

## Alternativas consideradas
* **Triangulación automática vía USD:** Descartada por poder ocultar tasas faltantes e incumplir `INV-02`.

## Consecuencias
* Consolidación transparente y 100% reproducible.
