// monedasServicio.ts — Llamadas al núcleo relacionadas con monedas: catálogo, monedas propias y moneda base (RF-CAM-01, RF-CAM-02).
// Sin estado de React ni reglas de negocio.
import { invocar } from "./invocar";
import type { CrearMonedaPayload, MonedaDto } from "../tipos/moneda";

// Pide al núcleo el catálogo de monedas: las de fábrica (VES, USD, EUR, USDT) más las propias
export function listarMonedas(): Promise<MonedaDto[]> {
  return invocar<MonedaDto[]>("listar_monedas");
}

// Añade una moneda propia. Si el código está repetido o los datos no son válidos, el núcleo la rechaza
export function crearMoneda(payload: CrearMonedaPayload): Promise<MonedaDto> {
  return invocar<MonedaDto>("crear_moneda", { payload });
}

// Devuelve el código de la moneda base actual (por defecto "USD")
export function obtenerMonedaBase(): Promise<string> {
  return invocar<string>("obtener_moneda_base");
}

// Cambia la moneda base. No modifica ningún movimiento ni saldo: solo la moneda del total consolidado
export function cambiarMonedaBase(codigo: string): Promise<void> {
  return invocar<void>("cambiar_moneda_base", { payload: { nueva_moneda_base: codigo } });
}
