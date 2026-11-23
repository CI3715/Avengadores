// usePatrimonio.ts — Hook de la pantalla "Patrimonio" (Entrega 4). Pide al núcleo el patrimonio a la fecha indicada
// y expone { patrimonio, cargando, error, recargar }. La conversión y el total los calcula siempre el núcleo (RF-CAM-04).
// También se recarga solo cuando la sincronización trae gastos de grupo al libro (Entrega 7).
import { useCallback, useEffect, useState } from "react";
import { consultarPatrimonio } from "../servicios/patrimonioServicio";
import { useAlCambiarLibro } from "./useSincronizacion";
import type { PatrimonioDto } from "../tipos/patrimonio";
import type { ErrorApp } from "../tipos/errores";

// fecha: día de consulta "AAAA-MM-DD"; sin fecha, el núcleo usa la de hoy
export function usePatrimonio(fecha?: string) {
  const [patrimonio, setPatrimonio] = useState<PatrimonioDto | null>(null); // null hasta la primera respuesta
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<ErrorApp | null>(null);

  // Pide al núcleo el patrimonio a la fecha elegida.
  // La pantalla también lo llama después de cambiar la moneda base o registrar una tasa.
  const recargar = useCallback(async () => {
    setCargando(true);
    setError(null);
    try {
      setPatrimonio(await consultarPatrimonio(fecha));
    } catch (e) {
      setError(e as ErrorApp);
    } finally {
      setCargando(false);
    }
  }, [fecha]);

  // Carga el patrimonio al abrir la pantalla y cada vez que cambia la fecha de consulta
  useEffect(() => {
    recargar();
  }, [recargar]);

  // Vuelve a pedirlo cuando la sincronización aplicó gastos de grupo (cambian saldos y total)
  useAlCambiarLibro(recargar);

  return { patrimonio, cargando, error, recargar };
}
