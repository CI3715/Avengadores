// fuentes.ts — Fuentes de las tasas de cambio (de dónde salió el valor: BCV, casa de cambio…).
// Fuentes que trae la app de fábrica y cómo saber si dos textos son la misma fuente. No hay cálculos de dinero aquí.

// Fuentes que aparecen siempre en el desplegable "Fuente", en este orden
export const FUENTES_DE_FABRICA = ["BCV", "Estimación propia", "Casa de cambio"];

// La fuente se compara sin espacios de más ni mayúsculas: "BCV", "bcv" y " Bcv " son la misma fuente
export function claveFuente(fuente: string): string {
  return fuente.trim().toLowerCase();
}
