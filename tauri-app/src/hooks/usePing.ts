import { useCallback, useRef, useState } from "react";
import { hacerPing } from "../servicios/servidorServicio";
import type { ErrorApp } from "../tipos/errores";
import type { ResultadoPing } from "../tipos/ping";
import { useUltimaConsulta } from "./useUltimaConsulta";

export function usePing() {
  const [resultado, setResultado] = useState<ResultadoPing | null>(null);
  const [errorIpc, setErrorIpc] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const enCurso = useRef(false);
  const iniciarConsulta = useUltimaConsulta();

  const verificar = useCallback(async () => {
    if (enCurso.current) return;
    const esUltima = iniciarConsulta();
    if (!esUltima()) return;
    enCurso.current = true;
    setLoading(true);
    setResultado(null);
    setErrorIpc(null);

    try {
      const respuesta = await hacerPing();
      if (esUltima()) setResultado(respuesta);
    } catch (error) {
      if (esUltima()) setErrorIpc((error as ErrorApp).mensaje);
    } finally {
      enCurso.current = false;
      if (esUltima()) setLoading(false);
    }
  }, [iniciarConsulta]);

  return {
    data: resultado?.datos ?? null,
    loading,
    error: resultado?.error?.mensaje ?? errorIpc,
    statusCode: resultado?.codigo_http ?? null,
    latencia: resultado?.latencia_ms ?? null,
    verificar,
  };
}
