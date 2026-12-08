// usePatrimonio.ts — Hook de la pantalla "Patrimonio" (Entrega 4). Pide al núcleo el patrimonio a la fecha indicada
// y expone { patrimonio, cargando, error, recargar }. La conversión y el total los calcula siempre el núcleo (RF-CAM-04).
// También se recarga solo cuando la sincronización trae gastos de grupo al libro (Entrega 7).
import { useCallback, useEffect, useState } from "react";
import { consultarPatrimonio, consultarEvolucionPatrimonio } from "../servicios/patrimonioServicio";
import { useAlCambiarLibro } from "./useCambiosLibro";
import { useUltimaConsulta } from "./useUltimaConsulta";
import type { PatrimonioDto, EvolucionPatrimonioDto  } from "../tipos/patrimonio";
import type { ErrorApp } from "../tipos/errores";

// fecha: día de consulta "AAAA-MM-DD"; sin fecha, el núcleo usa la de hoy
export function usePatrimonio(fecha?: string) {
  const [patrimonio, setPatrimonio] = useState<PatrimonioDto | null>(null); // null hasta la primera respuesta
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<ErrorApp | null>(null);

  // Pide al núcleo el patrimonio a la fecha elegida.
  // La pantalla también lo llama después de cambiar la moneda base o registrar una tasa.
  const iniciarConsulta = useUltimaConsulta();
  const recargar = useCallback(async () => {
    const esUltima = iniciarConsulta();
    setCargando(true);
    setError(null);
    try {
      const respuesta = await consultarPatrimonio(fecha);
      if (esUltima()) setPatrimonio(respuesta);
    } catch (e) {
      if (esUltima()) setError(e as ErrorApp);
    } finally {
      if (esUltima()) setCargando(false);
    }
  }, [fecha, iniciarConsulta]);

  // Carga el patrimonio al abrir la pantalla y cada vez que cambia la fecha de consulta
  useEffect(() => {
    recargar();
  }, [recargar]);

  // Vuelve a pedirlo cuando la sincronización aplicó gastos de grupo (cambian saldos y total)
  useAlCambiarLibro(recargar);

  return { patrimonio, cargando, error, recargar };
}

export interface ParametrosEvolucionPatrimonio {
  fechaInicio: string;
  fechaFin: string;
  cuentaId?: string | null;
}

export function useEvolucionPatrimonio({
  fechaInicio,
  fechaFin,
  cuentaId = null,
}: ParametrosEvolucionPatrimonio) {
  const [evolucion, setEvolucion] = useState<EvolucionPatrimonioDto | null>(null);
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<ErrorApp | null>(null);

  const iniciarConsulta = useUltimaConsulta();

  const recargar = useCallback(async () => {
    const esUltima = iniciarConsulta();
    setCargando(true);
    setError(null);
    try {
      const respuesta = await consultarEvolucionPatrimonio({
        fechaInicio,
        fechaFin,
        cuentaId,
      });
      if (esUltima()) setEvolucion(respuesta);
    } catch (e) {
      if (esUltima()) setError(e as ErrorApp);
    } finally {
      if (esUltima()) setCargando(false);
    }
  }, [fechaInicio, fechaFin, cuentaId, iniciarConsulta]);

  useEffect(() => {
    recargar();
  }, [recargar]);

  useAlCambiarLibro(recargar);

  return { evolucion, cargando, error, recargar };
}
