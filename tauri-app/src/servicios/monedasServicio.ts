// monedasServicio.ts — Llamadas al núcleo relacionadas con monedas. listarMonedas() usa invoke('listar_monedas') y devuelve el catálogo (RF-CAM-01). Sin estado de React ni reglas de negocio.
import { invocar } from "./invocar";
import type { MonedaDto } from "../tipos/moneda";

export function listarMonedas(): Promise<MonedaDto[]> {
  return invocar<MonedaDto[]>("listar_monedas");
}
