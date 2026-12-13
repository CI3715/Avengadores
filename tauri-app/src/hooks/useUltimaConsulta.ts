import { useCallback, useLayoutEffect, useMemo } from "react";

// Solo la última lectura del ámbito visible puede actualizar la pantalla.
export function useUltimaConsulta(ambito: string | false = "") {
  const ciclo = useMemo(() => ({ activo: false, ultima: 0 }), [ambito]);

  useLayoutEffect(() => {
    ciclo.activo = ambito !== false;
    return () => {
      ciclo.activo = false;
      ciclo.ultima++;
    };
  }, [ambito, ciclo]);

  return useCallback(() => {
    const consulta = ++ciclo.ultima;
    return () => ciclo.activo && consulta === ciclo.ultima;
  }, [ciclo]);
}
