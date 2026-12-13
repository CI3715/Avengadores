import { invoke, type InvokeArgs } from "@tauri-apps/api/core";
import type { ErrorApp, ErrorValidacionDto } from "../tipos/errores";

const MENSAJE_GENERICO = "No se pudo completar la operación. Intenta nuevamente.";
const MENSAJE_SERVIDOR = "El servidor central no pudo completar la solicitud. Intenta nuevamente.";
const MENSAJES_POR_CAMPO = new Map([
  ["sistema", MENSAJE_GENERICO],
  ["servidor", "No se pudo comunicar con el servidor central. Intenta nuevamente."],
  ["respuesta", "El servidor central devolvió una respuesta inesperada. Intenta nuevamente."],
  ["error_servidor", MENSAJE_SERVIDOR],
  ["http", MENSAJE_SERVIDOR],
]);

function normalizarError(comando: string, error: unknown): ErrorApp {
  if (error === `Command ${comando} not found`) {
    return { campo: null, mensaje: MENSAJE_GENERICO, codigo: "comando_no_disponible" };
  }

  if (typeof error !== "object" || error === null) {
    return { campo: null, mensaje: MENSAJE_GENERICO };
  }

  const { campo, mensaje } = error as Partial<ErrorValidacionDto>;
  const campoValidado = typeof campo === "string" ? campo.trim() : "";
  if (!campoValidado || typeof mensaje !== "string") {
    return { campo: null, mensaje: MENSAJE_GENERICO };
  }

  if (comando === "iniciar_sesion" && campoValidado === "sesion") {
    return { campo: campoValidado, mensaje: "No se pudo guardar la sesión de forma segura. Intenta nuevamente." };
  }

  return {
    campo: campoValidado,
    mensaje: MENSAJES_POR_CAMPO.get(campoValidado) ?? (mensaje.trim() || MENSAJE_GENERICO),
  };
}

export async function invocar<T>(comando: string, args?: InvokeArgs): Promise<T> {
  try {
    return await invoke<T>(comando, args);
  } catch (error) {
    throw normalizarError(comando, error);
  }
}
