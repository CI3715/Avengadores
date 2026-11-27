// invocar.ts — Envoltorio único sobre invoke() de Tauri: llama al comando Rust, tipa la respuesta y convierte cualquier error en un ErrorApp legible, sin trazas técnicas (RNF-18). Todos los demás servicios lo usan.
import { invoke, type InvokeArgs } from "@tauri-apps/api/core";
import type { ErrorApp } from "../tipos/errores";

// Mensaje que ve el usuario cuando el error es técnico o desconocido
const MENSAJE_GENERICO = "No se pudo completar la operación. Intenta nuevamente.";

/** Prefijos de errores técnicos que nunca se muestran tal cual al usuario. */
const PREFIJOS_TECNICOS = ["Error de repositorio", "Fallo al bloquear", "invalid args"];

/** Prefijo que agrega ErrorAplicacion::Dominio al convertirse en texto. */
const PREFIJO_DOMINIO = "Error de dominio: ";

// Revisa si el error que llegó tiene la forma { campo, mensaje } (el formato ordenado del núcleo)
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
  // 1. Formato ordenado: se usa tal cual y el formulario puede marcar el campo
  if (esErrorValidacion(error)) {
    return { campo: error.campo, mensaje: error.mensaje };
  }

  // 2. Texto: los técnicos se cambian por el mensaje genérico; los del dominio se muestran sin el prefijo
  if (typeof error === "string") {
    if (PREFIJOS_TECNICOS.some((prefijo) => error.startsWith(prefijo))) {
      return { campo: null, mensaje: MENSAJE_GENERICO };
    }
    const mensaje = error.startsWith(PREFIJO_DOMINIO) ? error.slice(PREFIJO_DOMINIO.length) : error;
    return { campo: null, mensaje };
  }

  // 3. Cualquier otra cosa (por ejemplo, la app abierta fuera de Tauri): mensaje genérico
  return { campo: null, mensaje: MENSAJE_GENERICO };
}

// Llama a un comando de Rust y devuelve su respuesta con el tipo indicado (T).
// Si falla, lanza un ErrorApp ya listo para mostrar en pantalla.
export async function invocar<T>(
  comando: string,
  args?: InvokeArgs,
  { registrarDetalleError = true } = {},
): Promise<T> {
  try {
    return await invoke<T>(comando, args);
  } catch (error) {
    // Las operaciones con datos sensibles pueden omitir el detalle del error en consola.
    if (registrarDetalleError) {
      console.error(`Error en el comando '${comando}':`, error);
    }
    throw normalizarError(error);
  }
}
