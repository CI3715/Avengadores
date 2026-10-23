// entradaMonto.ts — Ayudas para el texto que el usuario escribe en un campo de monto: formato local con coma decimal (RNF-20) y conversión al formato que entiende Rust ("1250.50"). No valida reglas de negocio (negativos, decimales por moneda): eso lo decide el núcleo.

/**
 * Limpia lo que el usuario escribe: deja un "-" inicial, dígitos y una sola coma decimal.
 * Los puntos se quitan porque en el formato local son separadores de miles ("1.250,50").
 * Si el usuario escribe un punto al final y aún no hay coma (teclado numérico), se toma como coma.
 */
export function limpiarEntradaMonto(texto: string): string {
  let limpio = texto;
  // Punto escrito al final sin coma previa: se cambia por coma decimal
  if (!limpio.includes(",") && limpio.endsWith(".") && limpio.indexOf(".") === limpio.length - 1) {
    limpio = limpio.slice(0, -1) + ",";
  }
  // Se borra todo lo que no sea dígito, coma o guion
  limpio = limpio.replace(/[^\d,-]/g, "");

  // El guion solo vale al inicio; si hay varias comas, se queda solo la primera
  const negativo = limpio.startsWith("-");
  const [entero, ...decimales] = limpio.replace(/-/g, "").split(",");
  const numero = decimales.length > 0 ? `${entero},${decimales.join("")}` : entero;

  return (negativo ? "-" : "") + numero;
}

/**
 * Convierte el texto local ("1250,50") al formato del núcleo ("1250.50").
 * Un campo vacío se envía como "0". Devuelve null si el texto no es un número completo (ej. "-" o ",5").
 */
export function entradaMontoParaNucleo(texto: string): string | null {
  if (texto === "") return "0";
  // Debe ser: guion opcional, al menos un dígito y, si hay coma, decimales opcionales
  if (!/^-?\d+(,\d*)?$/.test(texto)) return null;
  // "10," se envía como "10" y la coma pasa a ser punto
  return texto.replace(/,$/, "").replace(",", ".");
}
