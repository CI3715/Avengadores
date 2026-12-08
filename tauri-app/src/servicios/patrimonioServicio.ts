// patrimonioServicio.ts — Llamada al núcleo para consultar el patrimonio consolidado en la moneda base (RF-INF-01, RF-CAM-04).
// La conversión, la tasa vigente y el redondeo los calcula el núcleo; la interfaz solo muestra el resultado.
import { invocar } from "./invocar";
import type { PatrimonioDto, EvolucionPatrimonioDto } from "../tipos/patrimonio";

// Pide el patrimonio a una fecha ("AAAA-MM-DD"). Sin fecha, el núcleo usa la de hoy
export function consultarPatrimonio(fecha?: string): Promise<PatrimonioDto> {
  return invocar<PatrimonioDto>("consultar_patrimonio", { fecha: fecha ?? null });
}

export function consultarEvolucionPatrimonio(params: {
  fechaInicio: string;
  fechaFin: string;
  cuentaId?: string | null;
}): Promise<EvolucionPatrimonioDto> {
  return invocar<EvolucionPatrimonioDto>("consultar_evolucion_patrimonio", {
    fecha_inicio: params.fechaInicio,
    fecha_fin: params.fechaFin,
    cuenta_id: params.cuentaId ?? null,
  });
}
