import { useEffect, useState } from "react";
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
  const textoConsulta = texto.trim();
  const activa = habilitada && textoConsulta !== "";
  const [respuesta, setRespuesta] = useState<{
    texto: string;
    sugerencia: SugerenciaCategoria | null;
  } | null>(null);

  useEffect(() => {
    setRespuesta(null);
    if (!activa) return;

    let vigente = true;
    const timer = window.setTimeout(async () => {
      let sugerencia: SugerenciaCategoria | null = null;
      try {
        sugerencia = await sugerirCategoriaLocal({ texto: textoConsulta });
      } catch {
        // La selección manual sigue disponible si falla la sugerencia.
      }
      if (vigente) setRespuesta({ texto: textoConsulta, sugerencia });
    }, debounceMs);

    return () => {
      vigente = false;
      window.clearTimeout(timer);
    };
  }, [activa, textoConsulta, debounceMs]);

  const actual = activa && respuesta?.texto === textoConsulta;
  return {
    sugerencia: actual ? respuesta.sugerencia : null,
    cargando: activa && !actual,
  };
}
