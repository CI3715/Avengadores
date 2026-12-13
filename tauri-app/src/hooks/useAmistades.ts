// useAmistades.ts — Hook de la pantalla "Amigos" (Entrega 6, RF-SOC-04 a RF-SOC-06).
// Con sesión activa carga los amigos y las invitaciones pendientes, y expone las acciones:
// buscar (nombre de usuario exacto), invitar, responder (aceptar o rechazar) y eliminar una amistad.
// Después de cada acción vuelve a pedir el listado al servidor: aquí no se decide quién es amigo de quién.
// Si el servidor responde que la sesión venció, se avisa a useSesion para mostrar "Tu sesión venció".
import { useCallback, useLayoutEffect, useState } from "react";
import {
  buscarUsuario,
  eliminarAmistad,
  invitarAmigo,
  listarAmistades,
  responderInvitacionAmistad,
} from "../servicios/amistadesServicio";
import { useSesion } from "./useSesion";
import { useUltimaConsulta } from "./useUltimaConsulta";
import type { ListadoAmistadesDto, UsuarioPublicoDto } from "../tipos/amistad";
import type { ErrorApp } from "../tipos/errores";

// activo: true solo con sesión activa (sin sesión no se llama al servidor)
export function useAmistades(activo: boolean) {
  const { usuario, marcarSesionVencida } = useSesion();
  const iniciarConsulta = useUltimaConsulta(activo && (usuario?.nombre_de_usuario ?? ""));
  const [listado, setListado] = useState<ListadoAmistadesDto | null>(null);
  const [cargando, setCargando] = useState(false);
  const [error, setError] = useState<ErrorApp | null>(null);

  // Si la sesión venció, se avisa a toda la app; el error se devuelve igual para quien llamó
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
      const nuevoListado = await listarAmistades();
      if (esUltima()) setListado(nuevoListado);
    } catch (e) {
      if (esUltima()) setError(revisarError(e));
    } finally {
      if (esUltima()) setCargando(false);
    }
  }, [iniciarConsulta, revisarError]);

  // Carga al abrir la pantalla con sesión; sin sesión se olvida el listado
  useLayoutEffect(() => {
    setListado(null);
    if (activo) {
      recargar();
    } else {
      setError(null);
      setCargando(false);
    }
  }, [activo, recargar]);

  // Ejecuta una acción, recarga el listado y, si falla, lanza el ErrorApp para que la pantalla lo muestre
  const ejecutar = useCallback(
    async <T,>(accion: () => Promise<T>): Promise<T> => {
      try {
        const resultado = await accion();
        await recargar();
        return resultado;
      } catch (e) {
        throw revisarError(e);
      }
    },
    [recargar, revisarError],
  );

  const buscar = useCallback(
    async (usuario: string): Promise<UsuarioPublicoDto> => {
      try {
        return await buscarUsuario(usuario);
      } catch (e) {
        throw revisarError(e);
      }
    },
    [revisarError],
  );

  const invitar = useCallback((usuarioId: string) => ejecutar(() => invitarAmigo(usuarioId)), [ejecutar]);
  const responder = useCallback(
    (amistadId: string, aceptar: boolean) => ejecutar(() => responderInvitacionAmistad(amistadId, aceptar)),
    [ejecutar],
  );
  const eliminar = useCallback((amistadId: string) => ejecutar(() => eliminarAmistad(amistadId)), [ejecutar]);

  return { listado, cargando, error, recargar, buscar, invitar, responder, eliminar };
}
