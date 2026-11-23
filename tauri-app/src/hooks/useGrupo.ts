// useGrupo.ts — Hook del detalle de un grupo (Entrega 6, RF-COM-02, RF-COM-04, RF-COM-08): miembros, gastos y balances.
// Expone invitar a un amigo (solo el administrador; lo revisa el servidor) y registrar un gasto.
// Después de cada acción vuelve a pedir el grupo: los balances los calcula el servidor, nunca la pantalla.
//
// Entrega 7 (RNF-17, ESC-09):
//  - Si el servidor no responde, Rust devuelve la última copia guardada del grupo (es_copia_local) o, si no hay copia,
//    un error { campo: "servidor" }.
//  - Registrar un gasto con el grupo en copia local, o cuando el envío falla por falta de conexión, lo guarda en la cola
//    de este dispositivo ("Pendiente de envío"); Rust crea su clave una sola vez y lo envía cuando vuelve la conexión.
//    El balance del grupo no cambia hasta que el servidor lo confirme.
//  - Con conexión, después de registrar se sincroniza para traer tu parte al libro.
//  - El grupo se vuelve a pedir cuando la sincronización envía la cola o trae cambios, y cuando vuelve la conexión.
import { useCallback, useEffect, useState } from "react";
import { invitarMiembroGrupo, obtenerGrupo, registrarGasto as registrarGastoServicio } from "../servicios/gruposServicio";
import { listarColaOffline, registrarGastoGrupoOffline } from "../servicios/sincronizacionServicio";
import { useSesion } from "./useSesion";
import { useAlCambiarLibro, useSincronizacion } from "./useSincronizacion";
import type { GrupoDetalleDto, RegistrarGastoPayload } from "../tipos/grupo";
import type { GastoEnColaDto } from "../tipos/sincronizacion";
import type { ErrorApp } from "../tipos/errores";

// Cómo terminó el registro de un gasto: aceptado por el servidor o guardado en la cola para enviarlo después
export type ResultadoRegistroGasto = "registrado" | "en-cola";

export function useGrupo(grupoId: string, activo: boolean) {
  const { marcarSesionVencida } = useSesion();
  const { estado: estadoSincronizacion, sincronizar, refrescarEstado } = useSincronizacion();
  const [detalle, setDetalle] = useState<GrupoDetalleDto | null>(null);
  const [cargando, setCargando] = useState(false);
  const [error, setError] = useState<ErrorApp | null>(null);
  // Gastos de este grupo que esperan en la cola del dispositivo (pendientes de envío o rechazados)
  const [cola, setCola] = useState<GastoEnColaDto[]>([]);

  const revisarError = useCallback(
    (e: unknown): ErrorApp => {
      const errorApp = e as ErrorApp;
      if (errorApp.campo === "sesion") marcarSesionVencida();
      return errorApp;
    },
    [marcarSesionVencida],
  );

  const recargarCola = useCallback(async () => {
    try {
      const todos = await listarColaOffline();
      setCola(todos.filter((gasto) => gasto.grupo_id === grupoId));
    } catch {
      // Si no se pudo leer la cola, el grupo se sigue mostrando; la cola completa está en "Sincronización"
    }
  }, [grupoId]);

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
    await recargarCola();
  }, [grupoId, revisarError, recargarCola]);

  useEffect(() => {
    if (activo) {
      recargar();
    } else {
      setDetalle(null);
      setError(null);
      setCola([]);
    }
  }, [activo, recargar]);

  // La sincronización envió la cola o trajo cambios: el grupo y sus pendientes pudieron cambiar
  const recargarSiActivo = useCallback(() => {
    if (activo) recargar();
  }, [activo, recargar]);
  useAlCambiarLibro(recargarSiActivo);

  // Se estaba mostrando la copia guardada y la sincronización volvió a funcionar: se pide el grupo en vivo
  const esCopiaLocal = detalle?.es_copia_local ?? false;
  useEffect(() => {
    if (esCopiaLocal && estadoSincronizacion === "al-dia") recargarSiActivo();
  }, [esCopiaLocal, estadoSincronizacion, recargarSiActivo]);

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

  // Guarda el gasto en la cola de este dispositivo (nombre y moneda del grupo son solo para mostrar la cola)
  const encolar = useCallback(
    async (payload: RegistrarGastoPayload): Promise<ResultadoRegistroGasto> => {
      if (!detalle) {
        const sinGrupo: ErrorApp = { campo: null, mensaje: "No se pudo guardar el gasto. Intenta nuevamente." };
        throw sinGrupo;
      }
      const { concepto, monto, fecha, pagado_por, regla, participantes } = payload;
      await registrarGastoGrupoOffline(grupoId, {
        concepto,
        monto,
        fecha,
        pagado_por,
        regla,
        participantes,
        nombre_grupo: detalle.grupo.nombre,
        moneda: detalle.grupo.moneda,
      });
      await recargarCola();
      await refrescarEstado();
      return "en-cola";
    },
    [grupoId, detalle, recargarCola, refrescarEstado],
  );

  const registrarGasto = useCallback(
    async (payload: RegistrarGastoPayload): Promise<ResultadoRegistroGasto> => {
      // Con la copia guardada ya se sabe que no hay conexión: va directo a la cola
      if (detalle?.es_copia_local) return encolar(payload);

      try {
        await registrarGastoServicio(payload);
      } catch (e) {
        const errorApp = revisarError(e);
        // Sin conexión no se pierde: se guarda para enviarlo después
        if (errorApp.campo === "servidor") return encolar(payload);
        throw errorApp;
      }
      await recargar();
      // Trae tu parte de este gasto al libro personal (sin esperar: el estado se ve en la cabecera)
      sincronizar();
      return "registrado";
    },
    [detalle, encolar, recargar, revisarError, sincronizar],
  );

  return { detalle, cargando, error, cola, recargar, invitar, registrarGasto };
}
