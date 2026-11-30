# ADR-017: Co-creación con IA Local de Cátedra (pi)

* **Estado:** Aceptada
* **Fecha:** 2026-11-09
* **Decisores:** Equipo Avengadores

## Contexto
La cátedra solicita el uso documentado de la herramienta de IA local (`pi`) en el servidor institucional como parte del flujo de ingeniería de software.

## Decisión
Cada integrante de backend desarrolla entre 3 y 5 funciones atómicas por entrega usando `pi` vía SSH sin almacenar credenciales Git en el servidor remoto, revisando y probando localmente el código antes de integrarlo por PR.

## Alternativas consideradas
* **Uso ad-hoc sin trazabilidad:** Descartada para mantener orden y revisión humana obligatoria.

## Consecuencias
* Trazabilidad clara de funciones asistidas y validación obligatoria mediante tests y revisión de pares.
