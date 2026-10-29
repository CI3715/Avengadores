// usePatrimonio.ts — Hook de la pantalla "Patrimonio" (Entrega 4). Pide al núcleo el patrimonio a la fecha indicada
// y expone { patrimonio, cargando, error, recargar }. La conversión y el total los calcula siempre el núcleo (RF-CAM-04).
import { useCallback, useEffect, useState } from "react";
import { consultarPatrimonio } from "../servicios/patrimonioServicio";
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

  return { patrimonio, cargando, error, recargar };
}
