// useMonedaBase.ts — Hook para leer y cambiar la moneda base (RF-CAM-02). Expone { monedaBase, cargando, error, cambiarMonedaBase }.
// Cambiar la moneda base no altera ningún saldo: solo la moneda en la que se presenta el total consolidado.
import { useCallback, useEffect, useState } from "react";
import { cambiarMonedaBase as cambiarMonedaBaseServicio, obtenerMonedaBase } from "../servicios/monedasServicio";
import { useAvisarCambioLibro, useVersionLibro } from "./useCambiosLibro";
import type { ErrorApp } from "../tipos/errores";

export function useMonedaBase() {
  const [monedaBase, setMonedaBase] = useState<string | null>(null); // código actual, ej. "USD"; null mientras carga
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<ErrorApp | null>(null);

  const versionLibro = useVersionLibro("personal");
  const avisarCambioLibro = useAvisarCambioLibro();

  // Lee la moneda base al montar o al incorporar eventos al libro.
  useEffect(() => {
    // Evita actualizar el estado si la pantalla se cerró antes de que llegara la respuesta
    let activo = true;

    setCargando(true);
    setError(null);
    obtenerMonedaBase()
      .then((codigo) => {
        if (activo) setMonedaBase(codigo);
      })
      .catch((e: ErrorApp) => {
        if (activo) setError(e);
      })
      .finally(() => {
        if (activo) setCargando(false);
      });

    return () => {
      activo = false;
    };
  }, [versionLibro]);

  // Cambia la moneda base en el núcleo y, si lo acepta, actualiza la que se muestra.
  // Si lo rechaza, lanza el ErrorApp para que la pantalla muestre el mensaje.
  const cambiarMonedaBase = useCallback(async (codigo: string): Promise<void> => {
    await cambiarMonedaBaseServicio(codigo);
    setMonedaBase(codigo);
    avisarCambioLibro("personal");
  }, [avisarCambioLibro]);

  return { monedaBase, cargando, error, cambiarMonedaBase };
}
