// invocar.ts — Envoltorio único sobre invoke() de Tauri: llama al comando Rust, tipa la respuesta y convierte cualquier error en un ErrorApp legible, sin trazas técnicas (RNF-18). Todos los demás servicios lo usan.
import { invoke, type InvokeArgs } from "@tauri-apps/api/core";
import type { ErrorApp } from "../tipos/errores";

const MENSAJE_GENERICO = "No se pudo completar la operación. Intenta nuevamente.";

/** Prefijos de errores técnicos que nunca se muestran tal cual al usuario. */
const PREFIJOS_TECNICOS = ["Error de repositorio", "Fallo al bloquear", "invalid args"];

/** Prefijo que agrega ErrorAplicacion::Dominio al convertirse en texto. */
const PREFIJO_DOMINIO = "Error de dominio: ";

function esErrorValidacion(valor: unknown): valor is { campo: string; mensaje: string } {
  return (
    typeof valor === "object" &&
    valor !== null &&
    typeof (valor as { campo?: unknown }).campo === "string" &&
    typeof (valor as { mensaje?: unknown }).mensaje === "string"
  );
}

/**
 * Los comandos pueden rechazar con { campo, mensaje } (ErrorValidacionDto) o, mientras
 * el backend no lo cambie, con un texto. Este último se muestra como error general.
 */
function normalizarError(error: unknown): ErrorApp {
  if (esErrorValidacion(error)) {
    return { campo: error.campo, mensaje: error.mensaje };
  }

  if (typeof error === "string") {
    if (PREFIJOS_TECNICOS.some((prefijo) => error.startsWith(prefijo))) {
      return { campo: null, mensaje: MENSAJE_GENERICO };
    }
    const mensaje = error.startsWith(PREFIJO_DOMINIO) ? error.slice(PREFIJO_DOMINIO.length) : error;
    return { campo: null, mensaje };
  }

  return { campo: null, mensaje: MENSAJE_GENERICO };
}

export async function invocar<T>(comando: string, args?: InvokeArgs): Promise<T> {
  try {
    return await invoke<T>(comando, args);
  } catch (error) {
    // El detalle técnico queda en la consola de desarrollo; al usuario le llega un mensaje claro.
    console.error(`Error en el comando '${comando}':`, error);
    throw normalizarError(error);
  }
}
