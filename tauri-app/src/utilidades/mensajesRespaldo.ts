export function mensajeVersionRespaldo(mensaje: string, origen: "copia" | "lote"): string | null {
  const descripcion = origen === "copia" ? "La copia" : "El lote";
  const cifrada = /^Versión de formato no soportada \(archivo tiene versión (\d{1,8}), aplicación soporta (\d{1,8})\)\.?$/i.exec(mensaje);
  if (cifrada) return `${descripcion} usa la versión ${cifrada[1]} y esta aplicación admite la versión ${cifrada[2]}.`;

  const ndjson = /^Versión de formato(?: de respaldo)? no soportada: (?:CC_EXPORT|CC_BACKUP)_V(\d{1,8})\.?$/i.exec(mensaje)
    ?? /^Versión de formato no soportada en lote [\w.-]+ \((?:CC_EXPORT|CC_BACKUP)_V(\d{1,8})\)\.?$/i.exec(mensaje);
  return ndjson ? `${descripcion} usa la versión ${ndjson[1]}, que esta aplicación no admite.` : null;
}

const MENSAJES_CONTRASENA = new Map([
  ["La frase de paso debe tener al menos 12 caracteres.", "La contraseña debe tener al menos 12 caracteres."],
  ["Debes ingresar una frase de paso de al menos 12 caracteres.", "Escribe una contraseña de al menos 12 caracteres."],
  ["La frase de paso no puede estar vacía si deseas cifrar el respaldo.", "Escribe una contraseña para cifrar la copia."],
  ["La frase de paso no puede estar vacía", "Escribe una contraseña para cifrar la copia."],
]);

export function mensajeContrasenaRespaldo(mensaje: string, alternativa: string): string {
  return MENSAJES_CONTRASENA.get(mensaje) ?? alternativa;
}

export function esFalloCifradoRespaldo(mensaje: string): boolean {
  return mensaje === "Frase de paso incorrecta o archivo dañado" || mensaje === "Frase de paso incorrecta o archivo dañado.";
}

export function mensajeRechazoLote(motivo: string): string {
  const version = mensajeVersionRespaldo(motivo, "lote");
  if (version) return version;
  if (motivo.startsWith("Versión de formato no soportada")) return "El lote usa un formato que esta aplicación no admite.";

  const ilegible = /^Lote '([\w.-]+)' de '[\w.-]+' ilegible:/.exec(motivo);
  if (ilegible) return `No se pudo leer el lote ${ilegible[1]}. Comprueba el acceso al destino y sus permisos.`;

  const formato = /^Error de formato en lote ([\w.-]+) línea (\d{1,10}):/.exec(motivo);
  if (formato) return `El lote ${formato[1]} contiene un evento inválido en la línea ${formato[2]}.`;

  const codificacion = /^Error decodificando UTF-8 en lote ([\w.-]+):/.exec(motivo);
  if (codificacion) return `El lote ${codificacion[1]} contiene texto con una codificación inválida.`;

  return motivo;
}
