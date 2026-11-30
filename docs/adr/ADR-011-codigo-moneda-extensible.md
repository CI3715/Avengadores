# ADR-011: Código de Moneda Extensible en Stack (CodigoMoneda)

* **Estado:** Aceptada
* **Fecha:** 2026-10-26
* **Decisores:** Equipo Avengadores

## Contexto
Las cuentas y montos requieren soportar tanto las 4 monedas de fábrica (`USD`, `VES`, `EUR`, `USDT`) como monedas personalizadas creadas por el usuario (`MonedaCreada`), manteniendo semántica `Copy` en `dominio`.

## Decisión
Modelar `CodigoMoneda` con una variante fija de fábrica y una variante `Personalizada([u8; 5], u8)` alojada en el stack, con serialización directa a cadena en Serde.

## Alternativas consideradas
* **Usar `String` dentro de `Monto`:** Descartada para no perder `Copy` en operaciones de dominio.

## Consecuencias
* Códigos personalizados de hasta 5 caracteres ASCII sin asignaciones en heap.
