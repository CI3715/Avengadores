// fechas.ts — Ayudas para mostrar y preparar fechas en pantalla. No valida reglas de negocio (por ejemplo, que la fecha no sea futura): eso lo decide el núcleo.

// Agrega un cero a la izquierda: 5 -> "05"
function dosDigitos(numero: number): string {
  return String(numero).padStart(2, "0");
}

// Fecha de hoy en formato "AAAA-MM-DD", según el reloj del dispositivo.
// Es el valor por defecto del campo fecha al registrar un movimiento.
export function fechaDeHoy(): string {
  const hoy = new Date();
  return `${hoy.getFullYear()}-${dosDigitos(hoy.getMonth() + 1)}-${dosDigitos(hoy.getDate())}`;
}

// Convierte "2026-10-22" en "22/10/2026" (formato local, RNF-20).
// Se trabaja con el texto para no correr la fecha un día por la zona horaria.
export function formatearFecha(fechaIso: string): string {
  const [anio, mes, dia] = fechaIso.slice(0, 10).split("-");
  if (!anio || !mes || !dia) return fechaIso;
  return `${dia}/${mes}/${anio}`;
}
