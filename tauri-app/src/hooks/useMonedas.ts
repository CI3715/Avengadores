// useMonedas.ts — Hook que carga el catálogo de monedas al montar (vía monedasServicio) y expone { monedas, cargando, error } para el selector del formulario de nueva cuenta.
import { useEffect, useState } from "react";
import { listarMonedas } from "../servicios/monedasServicio";
import type { MonedaDto } from "../tipos/moneda";
import type { ErrorApp } from "../tipos/errores";

export function useMonedas() {
  const [monedas, setMonedas] = useState<MonedaDto[]>([]);   // catálogo que entrega el núcleo
  const [cargando, setCargando] = useState(true);             // true hasta que llega la respuesta
  const [error, setError] = useState<ErrorApp | null>(null);  // error para mostrar si la carga falla

  // Pide el catálogo una sola vez, al abrir el formulario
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

    // Al cerrar el formulario se marca como inactivo para ignorar una respuesta tardía
    return () => {
      activo = false;
    };
  }, []);

  return { monedas, cargando, error };
}
