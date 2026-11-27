// useTasas.ts — Hook de las pantallas de tasas de cambio (Entrega 4).
// Carga las tasas registradas (todas, o solo las de un par como "USD/VES") y expone
// { tasas, cargando, error, recargar, registrarTasa, eliminarTasa }. Después de registrar o eliminar vuelve a pedir la lista al núcleo.
import { useAlCambiarLibro } from "./useCambiosLibro";
import { useCallback, useEffect, useState } from "react";
import {
  eliminarTasa as eliminarTasaServicio,
  listarTasas,
  registrarTasa as registrarTasaServicio,
} from "../servicios/tasasServicio";
import type { RegistrarTasaPayload, TasaDto, TasaHistorialDto } from "../tipos/tasa";
import type { ErrorApp } from "../tipos/errores";

export function useTasas(par?: string) {
  const [historial, setHistorial] = useState<TasaHistorialDto[]>([]); // todas las tasas, en el orden del núcleo
  const [cargando, setCargando] = useState(true);              // true mientras se espera la respuesta
  const [error, setError] = useState<ErrorApp | null>(null);   // error para mostrar si la carga falla

  // Pide al núcleo la lista actualizada de tasas
  const recargar = useCallback(async () => {
    setCargando(true);
    setError(null);
    try {
      setHistorial(await listarTasas(par));
    } catch (e) {
      setError(e as ErrorApp);
    } finally {
      setCargando(false);
    }
  }, [par]);

  // Carga las tasas al abrir la pantalla y cada vez que cambia el par elegido
  useEffect(() => {
    recargar();
  }, [recargar]);

  useAlCambiarLibro(recargar, "personal");

  // Registra una tasa y recarga la lista.
  // Si el núcleo la rechaza, lanza el ErrorApp para que el formulario muestre el mensaje.
  const registrarTasa = useCallback(
    async (payload: RegistrarTasaPayload): Promise<TasaDto> => {
      const tasa = await registrarTasaServicio(payload);
      await recargar();
      return tasa;
    },
    [recargar],
  );

  // Elimina una tasa y recarga la lista
  const eliminarTasa = useCallback(
    async (tasaId: string): Promise<void> => {
      await eliminarTasaServicio(tasaId);
      await recargar();
    },
    [recargar],
  );

  // Las eliminadas no se muestran; se conserva el orden del núcleo (la primera de cada par es la vigente)
  const tasas = historial.filter((tasa) => !tasa.eliminada);

  return { tasas, cargando, error, recargar, registrarTasa, eliminarTasa };
}
