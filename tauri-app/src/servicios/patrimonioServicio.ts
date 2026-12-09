// patrimonioServicio.ts — Llamada al núcleo para consultar el patrimonio consolidado en la moneda base (RF-INF-01, RF-CAM-04).
// La conversión, la tasa vigente y el redondeo los calcula el núcleo; la interfaz solo muestra el resultado.
import { invocar } from "./invocar";
import type { PatrimonioDto, EvolucionPatrimonioDto, FiltrosInformeMensual } from "../tipos/patrimonio";

// Pide el patrimonio a una fecha ("AAAA-MM-DD"). Sin fecha, el núcleo usa la de hoy
export function consultarPatrimonio(fecha?: string): Promise<PatrimonioDto> {
  return invocar<PatrimonioDto>("consultar_patrimonio", { fecha: fecha ?? null });
}

export function consultarEvolucionPatrimonio(payload: FiltrosInformeMensual) {
  return invocar<EvolucionPatrimonioDto>("consultar_evolucion_patrimonio", { payload });
}

export function obtenerFechaContable(): Promise<string> {
  return invocar<string>("obtener_fecha_contable");
}
