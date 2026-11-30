# ADR-010: Elección de Licencia del Proyecto (Apache-2.0)

* **Estado:** Aceptada
* **Fecha:** 2026-11-30
* **Decisores:** Equipo Avengadores

## Contexto
Un repositorio público sin archivo `LICENSE` queda bajo "todos los derechos reservados", impidiendo su uso y contribución legal (Guía Técnica Sección 2.8, `RNF-22`, `RES-08`).

## Decisión
Adoptar la licencia **Apache License 2.0** (`LICENSE` en la raíz) acompañada de `THIRD-PARTY-NOTICES` con el inventario de dependencias directas de Rust y Node.js/TypeScript.

## Alternativas consideradas
* **MIT:** Válida, pero Apache-2.0 añade concesión expresa de patentes (recomendada en Guía Técnica 2.8).
* **GPL / AGPL:** Descartada para evitar restricciones de copyleft fuerte entre el instalador cliente y el servicio en red.

## Consecuencias
* Todas las piezas del monorepo comparten la misma licencia permisiva.
* Cada nueva dependencia debe verificarse por compatibilidad en `THIRD-PARTY-NOTICES`.
