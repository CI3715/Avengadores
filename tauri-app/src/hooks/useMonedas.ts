// useMonedas.ts — Hook que carga el catálogo de monedas al montar (vía monedasServicio) y expone
// { monedas, cargando, error, recargar, crearMoneda }. Lo usan los formularios (nueva cuenta, nueva tasa) y el catálogo de "Monedas y tasas".
import { useAlCambiarLibro } from "./useCambiosLibro";
import { useUltimaConsulta } from "./useUltimaConsulta";
import { useCallback, useEffect, useRef, useState } from "react";
import { crearMoneda as crearMonedaServicio, listarMonedas } from "../servicios/monedasServicio";
import type { CrearMonedaPayload, MonedaDto } from "../tipos/moneda";
import type { ErrorApp } from "../tipos/errores";

export function useMonedas() {
  const [monedas, setMonedas] = useState<MonedaDto[]>([]);   // catálogo que entrega el núcleo
  const [cargando, setCargando] = useState(true);             // true hasta que llega la respuesta
  const [error, setError] = useState<ErrorApp | null>(null);  // error para mostrar si la carga falla

  // Evita actualizar el estado si la pantalla se cerró antes de que llegara la respuesta
  const activo = useRef(true);

  // Pide al núcleo el catálogo actualizado
  const iniciarConsulta = useUltimaConsulta();
  const recargar = useCallback(async () => {
    const esUltima = iniciarConsulta();
    setCargando(true);
    setError(null);
    try {
      const datos = await listarMonedas();
      if (activo.current && esUltima()) setMonedas(datos);
    } catch (e) {
      if (activo.current && esUltima()) setError(e as ErrorApp);
    } finally {
      if (activo.current && esUltima()) setCargando(false);
    }
  }, [iniciarConsulta]);

  // Pide el catálogo una sola vez, al abrir la pantalla o el formulario
  useEffect(() => {
    activo.current = true;
    recargar();
    // Al cerrar se marca como inactivo para ignorar una respuesta tardía
    return () => {
      activo.current = false;
    };
  }, [recargar]);

  useAlCambiarLibro(recargar, "personal");

  // Crea una moneda propia y recarga el catálogo.
  // Si el núcleo la rechaza, lanza el ErrorApp para que el formulario muestre el mensaje.
  const crearMoneda = useCallback(
    async (payload: CrearMonedaPayload): Promise<MonedaDto> => {
      const moneda = await crearMonedaServicio(payload);
      await recargar();
      return moneda;
    },
    [recargar],
  );

  return { monedas, cargando, error, recargar, crearMoneda };
}
