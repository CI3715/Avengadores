import { useEffect, useState } from "react";
import type { ErrorApp } from "../tipos/errores";
import type { FiltrosInformeMensual, RangoInformeMensual } from "../tipos/patrimonio";
import { useVersionLibro } from "./useCambiosLibro";

export function useInformeMensual<T extends RangoInformeMensual>(
  consultar: (filtros: FiltrosInformeMensual) => Promise<T>,
) {
  const version = useVersionLibro();
  const [filtros, setFiltros] = useState<FiltrosInformeMensual>({});
  const [intento, setIntento] = useState(0);
  const [resultado, setResultado] = useState<{
    filtros: FiltrosInformeMensual;
    version: number;
    intento: number;
    informe?: T;
    error?: ErrorApp;
  }>();

  useEffect(() => {
    let vigente = true;
    consultar(filtros).then(
      (informe) => {
        if (vigente) setResultado({ filtros, version, intento, informe });
      },
      (error: ErrorApp) => {
        if (vigente) setResultado({ filtros, version, intento, error });
      },
    );
    return () => { vigente = false; };
  }, [consultar, filtros, version, intento]);

  const mismoFiltro = resultado?.filtros === filtros ? resultado : undefined;
  const actual = mismoFiltro?.version === version && mismoFiltro.intento === intento ? mismoFiltro : undefined;
  return {
    informe: actual?.informe,
    error: actual?.error,
    cargando: !actual,
    filtros,
    rangoResuelto: mismoFiltro?.informe,
    setFiltros,
    recargar: () => setIntento((anterior) => anterior + 1),
  };
}
