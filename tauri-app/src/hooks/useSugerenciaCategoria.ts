import { useEffect, useRef, useState } from "react";
import { sugerirCategoriaLocal } from "../servicios/categorias";
import type { SugerenciaCategoria } from "../tipos/sugerenciasTipos";

interface OpcionesSugerencia {
  texto: string;
  habilitada: boolean; // false en importaciones, sincronización o partes de grupo
  debounceMs?: number;
}

export function useSugerenciaCategoria({
  texto,
  habilitada,
  debounceMs = 80,
}: OpcionesSugerencia) {
  const [sugerencia, setSugerencia] = useState<SugerenciaCategoria | null>(null);
  const [cargando, setCargando] = useState(false);
  const peticionIdRef = useRef(0);

  useEffect(() => {
    const idActual = ++peticionIdRef.current;

    if (!habilitada || !texto.trim()) {
      setSugerencia(null);
      setCargando(false);
      return;
    }

    setCargando(true);
    const timer = window.setTimeout(async () => {
      try {
        const resultado = await sugerirCategoriaLocal({ texto });
        if (peticionIdRef.current === idActual) {
          setSugerencia(resultado);
        }
      } catch {
        if (peticionIdRef.current === idActual) {
          setSugerencia(null);
        }
      } finally {
        if (peticionIdRef.current === idActual) {
          setCargando(false);
        }
      }
    }, debounceMs);

    return () => {
      window.clearTimeout(timer);
    };
  }, [texto, habilitada, debounceMs]);

  return { sugerencia, cargando };
}
