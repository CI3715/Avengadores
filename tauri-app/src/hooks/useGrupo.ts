// useGrupo.ts — Hook del detalle de un grupo (Entrega 6, RF-COM-02, RF-COM-04, RF-COM-08): miembros, gastos y balances.
// Expone invitar a un amigo (solo el administrador; lo revisa el servidor) y registrar un gasto.
// Después de cada acción vuelve a pedir el grupo: los balances los calcula el servidor, nunca la pantalla.
import { useCallback, useEffect, useState } from "react";
import { invitarMiembroGrupo, obtenerGrupo, registrarGasto as registrarGastoServicio } from "../servicios/gruposServicio";
import { useSesion } from "./useSesion";
import type { GrupoDetalleDto, RegistrarGastoPayload } from "../tipos/grupo";
import type { ErrorApp } from "../tipos/errores";

export function useGrupo(grupoId: string, activo: boolean) {
  const { marcarSesionVencida } = useSesion();
  const [detalle, setDetalle] = useState<GrupoDetalleDto | null>(null);
  const [cargando, setCargando] = useState(false);
  const [error, setError] = useState<ErrorApp | null>(null);

  const revisarError = useCallback(
    (e: unknown): ErrorApp => {
      const errorApp = e as ErrorApp;
      if (errorApp.campo === "sesion") marcarSesionVencida();
      return errorApp;
    },
    [marcarSesionVencida],
  );

  const recargar = useCallback(async () => {
    setCargando(true);
    setError(null);
    try {
      setDetalle(await obtenerGrupo(grupoId));
    } catch (e) {
      setError(revisarError(e));
    } finally {
      setCargando(false);
    }
  }, [grupoId, revisarError]);

  useEffect(() => {
    if (activo) {
      recargar();
    } else {
      setDetalle(null);
      setError(null);
    }
  }, [activo, recargar]);

  const invitar = useCallback(
    async (usuarioId: string) => {
      try {
        await invitarMiembroGrupo(grupoId, usuarioId);
      } catch (e) {
        throw revisarError(e);
      }
    },
    [grupoId, revisarError],
  );

  const registrarGasto = useCallback(
    async (payload: RegistrarGastoPayload) => {
      try {
        await registrarGastoServicio(payload);
      } catch (e) {
        throw revisarError(e);
      }
      await recargar();
    },
    [recargar, revisarError],
  );

  return { detalle, cargando, error, recargar, invitar, registrarGasto };
}
