import { useCallback, useEffect, useRef, useState } from "react";
import {
  configurarSincronizacionPersonal,
  obtenerConfiguracionSincronizacionPersonal,
  sincronizarLibroPersonal,
} from "../servicios/sincronizacionPersonalServicio";
import type { ErrorApp } from "../tipos/errores";
import type {
  ConfiguracionSincronizacionPersonalDto,
  ConfigurarSincronizacionPersonalPayload,
  ResultadoSincronizacionPersonalDto,
} from "../tipos/sincronizacionPersonal";
import { esUrlGitValida } from "../utilidades/destinoSincronizacionPersonal";
import { useAvisarCambioLibro } from "./useCambiosLibro";

type Operacion = "cargando" | "guardando" | "sincronizando";

interface FalloSincronizacion {
  tipo: "sin-conexion" | "credenciales" | "error";
  mensaje: string;
}

function interpretarFallo({ campo, mensaje }: ErrorApp): FalloSincronizacion {
  if (campo === "credenciales_git" || mensaje.startsWith("Las credenciales fueron rechazadas")) {
    return { tipo: "credenciales", mensaje: "Git rechazó las credenciales. Abre Editar destino para actualizarlas." };
  }
  if (mensaje.startsWith("No se pudo llegar al repositorio o a la carpeta") ||
      /^Error al (listar|crear) (raíz|directorio)/.test(mensaje)) {
    return {
      tipo: "sin-conexion",
      mensaje: "No se pudo acceder al destino. Los eventos pendientes se conservan. Vuelve a intentarlo cuando el destino esté disponible.",
    };
  }
  const version = /^Versión de formato no soportada \(archivo tiene versión (\d+), aplicación soporta (\d+)\)$/.exec(mensaje);
  if (version) {
    return { tipo: "error", mensaje: `El lote usa la versión ${version[1]} y esta aplicación admite la versión ${version[2]}.` };
  }
  if (mensaje === "Frase de paso incorrecta o archivo dañado" || mensaje === "Frase de paso incorrecta o archivo dañado.") {
    return { tipo: "error", mensaje: "Frase de paso incorrecta o archivo dañado." };
  }
  return { tipo: "error", mensaje: "No se pudo sincronizar el libro. Revisa el destino e intenta de nuevo." };
}

function cambioDestino(
  anterior: ConfiguracionSincronizacionPersonalDto | null,
  nuevo: ConfigurarSincronizacionPersonalPayload,
): boolean {
  return anterior?.tipo_destino !== nuevo.tipo_destino ||
    anterior.ruta_destino !== nuevo.ruta_destino ||
    (nuevo.tipo_destino === "GIT" &&
      (anterior.url_git !== nuevo.url_git || (anterior.rama_git || "main") !== nuevo.rama_git));
}

function puedeSincronizar(configuracion: ConfiguracionSincronizacionPersonalDto | null): boolean {
  return Boolean(configuracion?.tipo_destino && configuracion.ruta_destino &&
    configuracion.tiene_frase_paso &&
    (configuracion.tipo_destino !== "GIT" || esUrlGitValida(configuracion.url_git ?? "")));
}

export function useSincronizacionPersonal() {
  const avisarCambioLibro = useAvisarCambioLibro();
  const [configuracion, setConfiguracion] = useState<ConfiguracionSincronizacionPersonalDto | null>(null);
  const [errorCarga, setErrorCarga] = useState<string | null>(null);
  const [resultado, setResultado] = useState<ResultadoSincronizacionPersonalDto | null>(null);
  const [fallo, setFallo] = useState<FalloSincronizacion | null>(null);
  const [operacion, setOperacion] = useState<Operacion | null>(null);
  const enCurso = useRef(false);
  const arranqueIniciado = useRef(false);

  const iniciar = useCallback((siguiente: Operacion) => {
    if (enCurso.current) return false;
    enCurso.current = true;
    setOperacion(siguiente);
    return true;
  }, []);

  const terminar = useCallback(() => {
    enCurso.current = false;
    setOperacion(null);
  }, []);

  const leerConfiguracion = useCallback(async (ignorarFechaAnterior = false) => {
    setErrorCarga(null);
    try {
      const leida = await obtenerConfiguracionSincronizacionPersonal();
      const vigente = ignorarFechaAnterior ? { ...leida, ultima_sincronizacion: null } : leida;
      setConfiguracion(vigente);
      return vigente;
    } catch {
      setConfiguracion(null);
      setErrorCarga("No se pudo leer la configuración de sincronización personal.");
      return null;
    }
  }, []);

  const cargar = useCallback(async () => {
    if (!iniciar("cargando")) return null;
    try {
      return await leerConfiguracion();
    } finally {
      terminar();
    }
  }, [iniciar, leerConfiguracion, terminar]);

  async function guardar(payload: ConfigurarSincronizacionPersonalPayload) {
    if (!iniciar("guardando")) {
      throw { campo: null, mensaje: "Espera a que termine la operación actual." } satisfies ErrorApp;
    }
    try {
      await configurarSincronizacionPersonal(payload);
      const cambio = cambioDestino(configuracion, payload);
      if (cambio) setResultado(null);
      setFallo(null);
      await leerConfiguracion(cambio);
    } finally {
      terminar();
    }
  }

  const destinoListo = puedeSincronizar(configuracion);

  const ejecutarSincronizacion = useCallback(async (destino: ConfiguracionSincronizacionPersonalDto | null) => {
    if (!puedeSincronizar(destino) || !iniciar("sincronizando")) return;
    setFallo(null);
    try {
      const informe = await sincronizarLibroPersonal();
      setResultado(informe);
      setConfiguracion((previa) => previa && { ...previa, ultima_sincronizacion: informe.fecha });
      if (informe.recibidos > 0) avisarCambioLibro("personal");
    } catch (e) {
      setFallo(interpretarFallo(e as ErrorApp));
      // Rust puede aplicar los eventos recibidos antes de encontrar un error al publicar.
      avisarCambioLibro("personal");
    } finally {
      terminar();
    }
  }, [iniciar, terminar, avisarCambioLibro]);

  // La configuración se lee al abrir la app. StrictMode puede repetir el efecto en desarrollo.
  useEffect(() => {
    if (arranqueIniciado.current) return;
    arranqueIniciado.current = true;
    void cargar().then(ejecutarSincronizacion);
  }, [cargar, ejecutarSincronizacion]);

  function sincronizar() {
    return ejecutarSincronizacion(configuracion);
  }

  return { configuracion, errorCarga, resultado, fallo, operacion, destinoListo, cargar, guardar, sincronizar };
}

export type SincronizacionPersonal = ReturnType<typeof useSincronizacionPersonal>;
