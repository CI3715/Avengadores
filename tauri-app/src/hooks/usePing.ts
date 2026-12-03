import { useState } from "react";
import { hacerPing } from "../servicios/servidorServicio";
import type { ErrorApp } from "../tipos/errores";
import type { ResultadoPing } from "../tipos/ping";

export function usePing() {
  const [resultado, setResultado] = useState<ResultadoPing | null>(null);
  const [errorIpc, setErrorIpc] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  async function verificar() {
    if (loading) return;
    setLoading(true);
    setResultado(null);
    setErrorIpc(null);

    try {
      setResultado(await hacerPing());
    } catch (error) {
      setErrorIpc((error as ErrorApp).mensaje);
    } finally {
      setLoading(false);
    }
  }

  return {
    data: resultado?.datos ?? null,
    loading,
    error: resultado?.error?.mensaje ?? errorIpc,
    statusCode: resultado?.codigo_http ?? null,
    latencia: resultado?.latencia_ms ?? null,
    verificar,
  };
}
