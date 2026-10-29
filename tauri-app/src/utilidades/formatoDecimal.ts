// formatoDecimal.ts — Muestra un número decimal que llega del núcleo como texto ("1024.5") en formato local ("1.024,5", RNF-20).
// Solo reacomoda el texto: no redondea, no quita decimales y no hace cuentas (INV-03).
// TEMPORAL: se usa para el valor de las tasas mientras el núcleo no envíe un valor_formateado.
// No sirve para montos de dinero: esos ya llegan formateados por el núcleo (saldo_formateado, total_formateado...).

// Convierte "1024.5" en "1.024,5", "-887.00" en "-887,00" y "0.00112739" en "0,00112739"
export function formatearDecimal(texto: string): string {
  const limpio = texto.trim();
  const negativo = limpio.startsWith("-");
  const [entero, decimales] = limpio.replace(/^[-+]/, "").split(".");

  // Separador de miles con punto, contando de derecha a izquierda: 1024 -> 1.024
  const enteroConMiles = entero.replace(/\B(?=(\d{3})+(?!\d))/g, ".");

  return (negativo ? "-" : "") + enteroConMiles + (decimales !== undefined ? `,${decimales}` : "");
}
