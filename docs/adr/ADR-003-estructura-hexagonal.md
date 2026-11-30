# ADR-003: Estructura Hexagonal y Regla de Dependencia

* **Estado:** Aceptada
* **Fecha:** 2026-10-12
* **Decisores:** Equipo Avengadores

## Contexto
Las reglas de negocio financieras no pueden acoplarse a SQLite, red, reloj del sistema ni a la interfaz gráfica (Guía Técnica Secciones 2.2 y 2.3).

## Decisión
Adoptar **Arquitectura Hexagonal (Puertos y Adaptadores)** dividida en tres crates:
1. `dominio`: entidades, invariantes y eventos puros sin dependencias externas de I/O.
2. `aplicacion`: casos de uso y puertos (*traits* `RepositorioLibro`, `RepositorioSincronizacion`, `Reloj`, `GeneradorId`, `CifradorRespaldo`, `TransporteSincronizacion`). Depende únicamente de `dominio`.
3. `infraestructura`: adaptadores reales (`RepositorioSqlite`, `RelojSistema`, `GeneradorIdUuid`, `CifradorXChaCha20`, transportes) y adaptadores en memoria para pruebas.

## Alternativas consideradas
* **Arquitectura en capas tradicional (MVC):** Descartada porque permite que los casos de uso importen SQLite directamente, dificultando pruebas rápidas y deterministas.

## Consecuencias
* Cobertura >= 80% alcanzable en `dominio` y `aplicacion` sin levantar bases de datos ni red.
* Todo puerto nuevo exige su implementación real y de prueba pasando las mismas pruebas de contrato.
