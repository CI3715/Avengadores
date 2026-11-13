// iniciales.ts — Iniciales de un nombre para el círculo del avatar, ej. "Ana Rodríguez" → "AR", "beto" → "B".
// Solo arma un texto para mostrar; no tiene ninguna regla de negocio.
export function iniciales(nombre: string): string {
  const letras = nombre
    .trim()
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((palabra) => palabra[0])
    .join("")
    .toUpperCase();
  return letras || "?";
}
