// useMonedas.ts — Hook que carga el catálogo de monedas al montar (vía monedasServicio) y expone { monedas, cargando, error } para el selector del formulario de nueva cuenta.
import { useEffect, useState } from "react";
import { listarMonedas } from "../servicios/monedasServicio";
import type { MonedaDto } from "../tipos/moneda";
import type { ErrorApp } from "../tipos/errores";

export function useMonedas() {
  const [monedas, setMonedas] = useState<MonedaDto[]>([]);
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<ErrorApp | null>(null);

  useEffect(() => {
    // Evita actualizar el estado si el componente se desmontó antes de que llegara la respuesta.
    let activo = true;

    listarMonedas()
      .then((datos) => {
        if (activo) setMonedas(datos);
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
  }, []);

  return { monedas, cargando, error };
}
