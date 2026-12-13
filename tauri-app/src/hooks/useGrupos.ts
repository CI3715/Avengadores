// useGrupos.ts — Hook de la pantalla "Grupos" (Entrega 6, RF-COM-01, RF-COM-02): con sesión activa carga mis grupos
// y las invitaciones pendientes, y expone crear un grupo (invitando a los amigos elegidos) y responder una invitación.
// Después de cada acción vuelve a pedir el listado al servidor. Si la sesión venció, se avisa a useSesion.
import { useCallback, useLayoutEffect, useState } from "react";
import { crearGrupo, invitarMiembroGrupo, listarGrupos, responderInvitacionGrupo } from "../servicios/gruposServicio";
import { useSesion } from "./useSesion";
import { useUltimaConsulta } from "./useUltimaConsulta";
import type { CrearGrupoPayload, GrupoDto, ListadoGruposDto } from "../tipos/grupo";
import type { ErrorApp } from "../tipos/errores";

// Resultado de crear un grupo: el grupo y, si alguna invitación falló, los mensajes de error
export interface GrupoCreado {
  grupo: GrupoDto;
  erroresInvitacion: string[];
}

export function useGrupos(activo: boolean) {
  const { usuario, marcarSesionVencida } = useSesion();
  const iniciarConsulta = useUltimaConsulta(activo && (usuario?.nombre_de_usuario ?? ""));
  const [listado, setListado] = useState<ListadoGruposDto | null>(null);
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
    const esUltima = iniciarConsulta();
    if (!esUltima()) return;
    setCargando(true);
    setError(null);
    try {
      const nuevoListado = await listarGrupos();
      if (esUltima()) setListado(nuevoListado);
    } catch (e) {
      if (esUltima()) setError(revisarError(e));
    } finally {
      if (esUltima()) setCargando(false);
    }
  }, [iniciarConsulta, revisarError]);

  useLayoutEffect(() => {
    setListado(null);
    if (activo) {
      recargar();
    } else {
      setError(null);
      setCargando(false);
    }
  }, [activo, recargar]);

  // Crea el grupo y después invita, uno por uno, a los amigos elegidos (el servidor revisa que sean amigos)
  const crear = useCallback(
    async (payload: CrearGrupoPayload, invitados: string[]): Promise<GrupoCreado> => {
      let grupo: GrupoDto;
      try {
        grupo = await crearGrupo(payload);
      } catch (e) {
        throw revisarError(e);
      }
      const erroresInvitacion: string[] = [];
      for (const usuarioId of invitados) {
        try {
          await invitarMiembroGrupo(grupo.id, usuarioId);
        } catch (e) {
          erroresInvitacion.push(revisarError(e).mensaje);
        }
      }
      await recargar();
      return { grupo, erroresInvitacion };
    },
    [recargar, revisarError],
  );

  const responder = useCallback(
    async (grupoId: string, aceptar: boolean) => {
      try {
        await responderInvitacionGrupo(grupoId, aceptar);
      } catch (e) {
        throw revisarError(e);
      }
      await recargar();
    },
    [recargar, revisarError],
  );

  return { listado, cargando, error, recargar, crear, responder };
}
