// useGrupo.ts — Hook del detalle de un grupo (Entrega 6, RF-COM-02, RF-COM-04, RF-COM-08): miembros, gastos y balances.
// Expone invitar a un amigo (solo el administrador; lo revisa el servidor) y registrar un gasto.
// Después de cada acción vuelve a pedir el grupo: los balances los calcula el servidor, nunca la pantalla.
//
// Entrega 7 (RNF-17, ESC-09):
//  - Si el servidor no responde, Rust devuelve la última copia guardada del grupo (es_copia_local) o, si no hay copia,
//    un error { campo: "servidor" }.
//  - Registrar un gasto con el grupo en copia local lo guarda en la cola de este dispositivo ("Pendiente de envío").
//    Si el grupo está en vivo pero el envío falla por falta de conexión, Rust ya lo guarda en la cola por su cuenta, con la
//    misma clave del intento. La pantalla espera la confirmación del comando antes de anunciar que se guardó en cola.
//    Se envía cuando vuelve la conexión y el balance del grupo no cambia hasta que el servidor lo confirme.
//  - Con conexión, después de registrar se sincroniza para traer tu parte al libro.
//  - El grupo se vuelve a pedir cuando la sincronización envía la cola o trae cambios, y cuando vuelve la conexión.
import { useCallback, useEffect, useLayoutEffect, useState } from "react";
import { invitarMiembroGrupo, obtenerGrupo, registrarGasto as registrarGastoServicio } from "../servicios/gruposServicio";
import { listarColaOffline, registrarGastoGrupoOffline } from "../servicios/sincronizacionServicio";
import { useSesion } from "./useSesion";
import { useAlCambiarLibro } from "./useCambiosLibro";
import { useSincronizacion } from "./useSincronizacion";
import { useUltimaConsulta } from "./useUltimaConsulta";
import type { GrupoDetalleDto, RegistrarGastoPayload, ResultadoRegistroGastoDto } from "../tipos/grupo";
import type { GastoEnColaDto } from "../tipos/sincronizacion";
import type { ErrorApp } from "../tipos/errores";

// Cómo terminó el registro de un gasto: aceptado por el servidor o guardado en la cola para enviarlo después
export type ResultadoRegistroGasto = "registrado" | "en-cola";

export function useGrupo(grupoId: string, activo: boolean) {
  const { usuario, marcarSesionVencida } = useSesion();
  const { estado: estadoSincronizacion, sincronizarTrasRegistrar, refrescarEstado } = useSincronizacion();
  const ambito = activo && `${usuario?.nombre_de_usuario ?? ""}:${grupoId}`;
  const iniciarConsulta = useUltimaConsulta(ambito);
  const iniciarConsultaCola = useUltimaConsulta(ambito);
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
    const esUltima = iniciarConsultaCola();
    if (!esUltima()) return;
    try {
      const todos = await listarColaOffline();
      const delGrupo = todos.filter((gasto) => gasto.grupo_id === grupoId);
      if (esUltima()) setCola(delGrupo);
    } catch {
      // La vista conserva los últimos gastos pendientes que pudo leer.
    }
  }, [grupoId, iniciarConsultaCola]);

  const recargar = useCallback(async () => {
    const esUltima = iniciarConsulta();
    if (!esUltima()) return;
    setCargando(true);
    setError(null);
    try {
      const nuevoDetalle = await obtenerGrupo(grupoId);
      if (esUltima()) setDetalle(nuevoDetalle);
    } catch (e) {
      if (esUltima()) setError(revisarError(e));
    } finally {
      if (esUltima()) setCargando(false);
    }
    if (esUltima()) await recargarCola();
  }, [grupoId, iniciarConsulta, revisarError, recargarCola]);

  useLayoutEffect(() => {
    setDetalle(null);
    setCola([]);
    if (activo) {
      recargar();
    } else {
      setError(null);
      setCargando(false);
    }
  }, [activo, recargar]);

  // La sincronización envió la cola o trajo cambios: el grupo y sus pendientes pudieron cambiar
  const recargarSiActivo = useCallback(() => {
    if (activo) recargar();
  }, [activo, recargar]);
  useAlCambiarLibro(recargarSiActivo, "compartido");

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

  // Guarda el gasto en la cola de este dispositivo, solo cuando el grupo es la copia guardada
  // (nombre y moneda del grupo son solo para mostrar la cola)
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
      await Promise.all([recargarCola(), refrescarEstado()]);
      return "en-cola";
    },
    [grupoId, detalle, recargarCola, refrescarEstado],
  );

  const registrarGasto = useCallback(
    async (payload: RegistrarGastoPayload): Promise<ResultadoRegistroGasto> => {
      // Con la copia guardada ya se sabe que no hay conexión: va directo a la cola
      if (detalle?.es_copia_local) return encolar(payload);

      let resultado: ResultadoRegistroGastoDto;
      try {
        resultado = await registrarGastoServicio(payload);
      } catch (e) {
        const errorApp = revisarError(e);
        if (errorApp.campo !== "servidor") throw errorApp;

        await Promise.all([recargarCola(), refrescarEstado()]);
        throw {
          campo: null,
          mensaje:
            "No se pudo confirmar qué pasó con el gasto. Revisa el grupo y los gastos pendientes de envío en Sincronización antes de volver a intentarlo.",
        } satisfies ErrorApp;
      }
      if (resultado.estado === "en_cola") {
        await Promise.all([recargarCola(), refrescarEstado()]);
        return "en-cola";
      }
      void sincronizarTrasRegistrar();
      return "registrado";
    },
    [detalle, encolar, recargarCola, refrescarEstado, revisarError, sincronizarTrasRegistrar],
  );

  return { detalle, cargando, error, cola, recargar, invitar, registrarGasto };
}
