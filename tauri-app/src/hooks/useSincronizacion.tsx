// useSincronizacion.tsx — Estado de la sincronización compartido por toda la app (Entrega 7, RF-COM-10, RNF-17).
// <SincronizacionProvider> va dentro de <SesionProvider> y se encarga de:
//  - sincronizar al abrir la app con sesión vigente, cada 5 minutos mientras está abierta y al volver la conexión
//    (las pantallas también llaman a sincronizar() después de registrar un gasto de grupo);
//  - no lanzar nunca dos sincronizaciones a la vez: si ya hay una en curso, se devuelve esa misma;
//  - mostrar un estado claro: "Sincronizando…", "Al día", "Sin conexión" o "Tu sesión venció, inicia sesión de nuevo";
//  - conservar la fecha de la última sincronización exitosa aunque un intento falle;
//  - avisar a las pantallas del libro (Mis cuentas, detalle de cuenta, Patrimonio) que se recarguen cuando llegan movimientos.
// Toda la lógica (cola, cursor, aplicar cada parte una sola vez) la hace Rust; aquí solo se llama y se muestra el resultado.
import { createContext, useCallback, useContext, useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { obtenerEstadoSincronizacion, sincronizarAhora } from "../servicios/sincronizacionServicio";
import { useAvisarCambioLibro } from "./useCambiosLibro";
import { useSesion } from "./useSesion";
import { useUltimaConsulta } from "./useUltimaConsulta";
import type { EstadoSincronizacionDto, ResultadoSincronizacionDto } from "../tipos/sincronizacion";
import type { ErrorApp } from "../tipos/errores";

// Cada cuánto se sincroniza sola mientras la app está abierta (Entrega 7 §2.4)
const CADA_CINCO_MINUTOS = 5 * 60 * 1000;

export type EstadoSincronizacion =
  | "inactiva"        // sin sesión: no se sincroniza
  | "sincronizando"
  | "al-dia"
  | "sin-conexion"
  | "sesion-vencida"
  | "error";          // el servidor respondió con otro problema; el mensaje está en mensajeError

// Texto para mostrar de cada estado
export const TEXTO_ESTADO_SINCRONIZACION: Record<EstadoSincronizacion, string> = {
  inactiva: "Sin sesión",
  sincronizando: "Sincronizando…",
  "al-dia": "Al día",
  "sin-conexion": "Sin conexión",
  "sesion-vencida": "Tu sesión venció, inicia sesión de nuevo",
  error: "No se pudo sincronizar",
};

interface ValorSincronizacion {
  estado: EstadoSincronizacion;
  ultimaSincronizacion: string | null; // fecha y hora ISO de la última sincronización exitosa
  cursor: number | null;               // hasta dónde se leyeron los cambios (null si todavía no se sabe)
  movimientosAplicados: number;        // gastos de grupo que ya están en el libro personal
  partesPendientes: number;            // partes recibidas que esperan una cuenta
  gastosEnCola: number;                // gastos sin conexión esperando envío
  gastosRechazados: number;            // gastos que el servidor rechazó
  mensajeError: string | null;
  ultimoResultado: ResultadoSincronizacionDto | null;
  sincronizar: () => Promise<ResultadoSincronizacionDto | null>;
  sincronizarTrasRegistrar: () => Promise<ResultadoSincronizacionDto | null>;
  refrescarEstado: () => Promise<void>; // vuelve a leer contadores y última fecha (sin llamar al servidor)
  avisarCambioLocal: () => void;        // el libro cambió por una acción local (ej. elegir la cuenta de un grupo)
}

const ContextoSincronizacion = createContext<ValorSincronizacion | null>(null);

export function SincronizacionProvider({ children }: { children: ReactNode }) {
  const { estado: estadoSesion, usuario, sesionVencida, marcarSesionVencida, comprobarSesion } = useSesion();
  const conSesion = estadoSesion === "activa";
  const ambitoSesion = (conSesion || estadoSesion === "sin-conexion") && (usuario?.nombre_de_usuario ?? "");
  const iniciarLecturaEstado = useUltimaConsulta(ambitoSesion);
  const iniciarSincronizacion = useUltimaConsulta(ambitoSesion);

  const [estado, setEstado] = useState<EstadoSincronizacion>("inactiva");
  const [resumen, setResumen] = useState<EstadoSincronizacionDto | null>(null);
  const [mensajeError, setMensajeError] = useState<string | null>(null);
  const [ultimoResultado, setUltimoResultado] = useState<ResultadoSincronizacionDto | null>(null);
  const avisarCambioLibro = useAvisarCambioLibro();

  // Sincronización en curso (para no lanzar otra en paralelo) y el estado de la sesión, sin rehacer las funciones
  const enCurso = useRef<{ respuesta: Promise<ResultadoSincronizacionDto | null>; vigente: () => boolean } | null>(null);
  const estadoSesionActual = useRef(estadoSesion);
  estadoSesionActual.current = estadoSesion;

  const refrescarEstado = useCallback(async () => {
    const esVigente = iniciarLecturaEstado();
    if (!esVigente()) return;
    try {
      const nuevoResumen = await obtenerEstadoSincronizacion();
      if (esVigente()) setResumen(nuevoResumen);
    } catch {
      // Se conservan los últimos contadores obtenidos.
    }
  }, [iniciarLecturaEstado]);

  const avisarCambioLocal = useCallback(() => avisarCambioLibro("compartido"), [avisarCambioLibro]);

  const ejecutarSincronizacion = useCallback(function ejecutar(actualizarGrupo = false): Promise<ResultadoSincronizacionDto | null> {
    if (estadoSesionActual.current !== "activa") {
      // La sesión guardada no se pudo comprobar por falta de conexión: se vuelve a intentar.
      // Si ahora responde, la sesión queda activa y la sincronización arranca sola.
      if (estadoSesionActual.current === "sin-conexion") {
        if (actualizarGrupo) avisarCambioLocal();
        comprobarSesion();
      }
      return Promise.resolve(null);
    }
    const previa = enCurso.current;
    if (previa) {
      if (previa.vigente() && !actualizarGrupo) return previa.respuesta;
      return previa.respuesta.then(() => ejecutar(actualizarGrupo));
    }
    const esVigente = iniciarSincronizacion();
    if (!esVigente()) return Promise.resolve(null);

    const respuesta = (async () => {
      let cambioCompartido = actualizarGrupo;
      setEstado("sincronizando");
      setMensajeError(null);
      try {
        const resultado = await sincronizarAhora();
        if (!esVigente()) return null;
        setUltimoResultado(resultado);
        setEstado("al-dia");
        // Si llegaron partes o se envió la cola, el libro o el grupo pudieron cambiar: las pantallas se recargan
        cambioCompartido ||= (
          resultado.eventos_procesados > 0 ||
          resultado.movimientos_nuevos > 0 ||
          resultado.gastos_despachados_offline > 0 ||
          resultado.descartados > 0
        );
        await refrescarEstado();
        return resultado;
      } catch (e) {
        if (!esVigente()) return null;
        const error = e as ErrorApp;
        if (error.campo === "sesion") {
          // Se detiene lo compartido; las finanzas personales siguen disponibles
          setEstado("sesion-vencida");
          marcarSesionVencida();
        } else if (error.campo === "servidor") {
          setEstado("sin-conexion");
        } else {
          setEstado("error");
          setMensajeError(error.mensaje);
        }
        return null;
      } finally {
        enCurso.current = null;
        if (esVigente() && cambioCompartido) avisarCambioLocal();
      }
    })();

    enCurso.current = { respuesta, vigente: esVigente };
    return respuesta;
  }, [iniciarSincronizacion, refrescarEstado, marcarSesionVencida, comprobarSesion, avisarCambioLocal]);

  const sincronizar = useCallback(() => ejecutarSincronizacion(), [ejecutarSincronizacion]);
  const sincronizarTrasRegistrar = useCallback(() => ejecutarSincronizacion(true), [ejecutarSincronizacion]);

  useLayoutEffect(() => {
    setResumen(null);
    setUltimoResultado(null);
    setMensajeError(null);
    setEstado("inactiva");
  }, [ambitoSesion]);

  // Al tener sesión (al abrir la app o al iniciar sesión) se leen los contadores y se sincroniza.
  // Al cerrar sesión se olvidan los datos del usuario anterior.
  useEffect(() => {
    if (conSesion || estadoSesion === "sin-conexion") refrescarEstado();
    if (conSesion) sincronizar();
  }, [conSesion, estadoSesion, refrescarEstado, sincronizar]);

  // Cada 5 minutos mientras la app está abierta y hay sesión
  useEffect(() => {
    if (!conSesion) return;
    const temporizador = window.setInterval(() => {
      sincronizar();
    }, CADA_CINCO_MINUTOS);
    return () => window.clearInterval(temporizador);
  }, [conSesion, sincronizar]);

  // Al volver la conexión: si la sesión no se pudo comprobar, primero se comprueba; si ya está activa, se sincroniza
  useEffect(() => {
    function alVolverLaConexion() {
      if (estadoSesion === "sin-conexion") {
        comprobarSesion();
      } else if (estadoSesion === "activa") {
        sincronizar();
      }
    }
    window.addEventListener("online", alVolverLaConexion);
    return () => window.removeEventListener("online", alVolverLaConexion);
  }, [estadoSesion, comprobarSesion, sincronizar]);

  // Estado que se muestra: sin sesión manda lo que diga la sesión (vencida, sin conexión o simplemente sin sesión)
  const estadoVisible: EstadoSincronizacion = conSesion
    ? estado
    : sesionVencida
      ? "sesion-vencida"
      : estadoSesion === "sin-conexion"
        ? "sin-conexion"
        : "inactiva";

  return (
    <ContextoSincronizacion.Provider
      value={{
        estado: estadoVisible,
        ultimaSincronizacion: ultimoResultado?.ultima_sincronizacion ?? resumen?.ultima_sincronizacion ?? null,
        cursor: resumen?.cursor ?? ultimoResultado?.nuevo_cursor ?? null,
        movimientosAplicados: resumen?.movimientos_aplicados ?? 0,
        partesPendientes: resumen?.partes_pendientes ?? ultimoResultado?.partes_pendientes ?? 0,
        gastosEnCola: resumen?.gastos_en_cola ?? 0,
        gastosRechazados: resumen?.gastos_rechazados ?? 0,
        mensajeError,
        ultimoResultado,
        sincronizar,
        sincronizarTrasRegistrar,
        refrescarEstado,
        avisarCambioLocal,
      }}
    >
      {children}
    </ContextoSincronizacion.Provider>
  );
}

// Devuelve el estado de la sincronización; solo funciona dentro de <SincronizacionProvider>
export function useSincronizacion(): ValorSincronizacion {
  const valor = useContext(ContextoSincronizacion);
  if (!valor) {
    throw new Error("useSincronizacion debe usarse dentro de <SincronizacionProvider>");
  }
  return valor;
}
