# ADR-019: Proyección Incremental en Memoria para Informes Mensuales (RF-INF-01, RF-INF-03, RNF-09)

* **Estado:** Aceptada
* **Fecha:** 2026-12-07
* **Decisores:** Equipo Avengadores

## Contexto
La Entrega 10 exige calcular en Rust la evolución mensual del patrimonio al cierre de cada mes (`RF-INF-01`) y la evolución mensual de ingresos, gastos y resultado neto (`RF-INF-03`), con ventana por defecto de 12 meses, filtros por rango/cuenta, marcado estricto de tasas faltantes (`RF-CAM-04`) y un tiempo de respuesta menor a 1 segundo para libros de 50.000 movimientos (`RNF-09`).

## Decisión
* Implementar una **proyección incremental en memoria de un solo paso** (`O(N log T)`) en `crates/aplicacion/src/proyeccion_e10.rs`, reutilizando `extraer_cuentas_y_movimientos` y un índice ordenado de tasas (`IndiceTasas`) con búsqueda binaria (`partition_point` en `O(log T)`).
* En `RF-INF-01`, avanzar cursores de cuentas y movimientos ordenados cronológicamente hasta cada fecha de cierre mensual, valorando saldos con `IndiceTasas` a la fecha de cierre.
* En `RF-INF-03`, acumular ingresos y gastos en un solo recorrido por mes con `Option<Decimal>` independiente por serie y `tasas_faltantes` explícito.

## Alternativas consideradas
* **Llamar `ConsultarPatrimonioUseCase` en bucle mes a mes (`O(M * N)`):** Descartada por recorrer todo el libro 12+ veces y hacer búsquedas lineales de tasas.
* **Tablas materializadas de saldos mensuales en SQLite:** Descartada por complejidad de invalidación ante eventos retroactivos, importaciones `.ccbk` y sincronización multi-dispositivo.

## Consecuencias
* Cero cambios al esquema SQLite (`eventos_libro` sigue siendo la única fuente de verdad).
* Cumple holgadamente `< 1 s` en libros de 50.000 movimientos manteniendo 100% de pureza en `crates/aplicacion`.
