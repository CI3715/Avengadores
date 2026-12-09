import { invocar } from "./invocar";
import type { EvolucionMensualDto, FiltrosInformeMensual } from "../tipos/patrimonio";

export function consultarEvolucionMensual(payload: FiltrosInformeMensual) {
  return invocar<EvolucionMensualDto>("consultar_evolucion_mensual", { payload });
}
