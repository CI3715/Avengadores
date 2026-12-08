import { invocar } from "./invocar";
import type { InformePatrimonioData } from "../tipos/patrimonioInforme";

export async function consultarInformePatrimonio(params: {
  fechaInicio: string;
  fechaFin: string;
  cuentaId?: string | null;
}): Promise<InformePatrimonioData> {
  return invocar<InformePatrimonioData>("consultar_informe_patrimonio", {
    fechaInicio: params.fechaInicio,
    fechaFin: params.fechaFin,
    cuentaId: params.cuentaId ?? null,
  });
}
