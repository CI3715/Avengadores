// compararMontos.ts — Compara dos montos escritos como texto decimal ("1250.50", "-30", "0.5") sin pasarlos a number, para no perder exactitud (INV-03).
// Se usa solo para la advertencia de saldo negativo antes de registrar un gasto (RF-LIB-04).
// DEUDA TÉCNICA: decidir si un gasto deja el saldo negativo es una regla del dominio; lo ideal es que el núcleo lo informe y esta utilidad se elimine.

// Separa un monto en signo, parte entera y decimales, quitando ceros que no aportan ("007.50" -> "7" y "5")
function separar(texto: string) {
  const limpio = texto.trim();
  const sinSigno = limpio.replace(/^[-+]/, "");
  const [entero = "", decimales = ""] = sinSigno.split(".");
  const enteroLimpio = entero.replace(/^0+/, "");
  const decimalesLimpios = decimales.replace(/0+$/, "");
  const esCero = enteroLimpio === "" && decimalesLimpios === "";
  return {
    negativo: limpio.startsWith("-") && !esCero, // "-0" cuenta como cero, no como negativo
    entero: enteroLimpio,
    decimales: decimalesLimpios,
  };
}

// Compara dos montos sin signo: 1 si a es mayor, -1 si es menor, 0 si son iguales
function compararSinSigno(a: ReturnType<typeof separar>, b: ReturnType<typeof separar>): number {
  // Más dígitos en la parte entera = número más grande
  if (a.entero.length !== b.entero.length) return a.entero.length > b.entero.length ? 1 : -1;
  // Mismo largo: se comparan dígito a dígito como texto
  if (a.entero !== b.entero) return a.entero > b.entero ? 1 : -1;
  // Parte entera igual: se igualan los decimales con ceros a la derecha y se comparan
  const largo = Math.max(a.decimales.length, b.decimales.length);
  const decimalesA = a.decimales.padEnd(largo, "0");
  const decimalesB = b.decimales.padEnd(largo, "0");
  if (decimalesA === decimalesB) return 0;
  return decimalesA > decimalesB ? 1 : -1;
}

// Compara dos montos con signo: 1 si a > b, -1 si a < b, 0 si son iguales
export function compararMontos(a: string, b: string): number {
  const montoA = separar(a);
  const montoB = separar(b);
  // Signos distintos: el positivo siempre es mayor
  if (montoA.negativo !== montoB.negativo) return montoA.negativo ? -1 : 1;
  const resultado = compararSinSigno(montoA, montoB);
  // Si los dos son negativos, el de mayor valor absoluto es el menor
  return montoA.negativo ? -resultado : resultado;
}

// true si registrar este gasto dejaría la cuenta en negativo, es decir, si el gasto es mayor que el saldo actual
export function gastoDejaSaldoNegativo(saldoActual: string, montoGasto: string): boolean {
  return compararMontos(montoGasto, saldoActual) > 0;
}
