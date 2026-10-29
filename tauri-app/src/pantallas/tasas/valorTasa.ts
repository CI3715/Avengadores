// valorTasa.ts — Texto para mostrar el valor de una tasa (ej. "Bs. 887,00"). Lo usan la tarjeta y el historial.
// El núcleo envía valor_formateado con el formato local y sin redondear los decimales de la tasa.
// Si por algún motivo no llegara, se muestra el valor tal como viene, sin formatearlo en la interfaz.
import type { TasaHistorialDto } from "../../tipos/tasa";

export function valorTasaParaMostrar(tasa: TasaHistorialDto, simboloDestino: string): string {
  return tasa.valor_formateado ?? `${simboloDestino} ${tasa.valor}`;
}
