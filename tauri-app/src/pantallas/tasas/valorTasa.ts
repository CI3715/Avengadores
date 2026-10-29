// valorTasa.ts — Texto para mostrar el valor de una tasa (ej. "Bs. 887,00"). Lo usan la tarjeta y el historial.
// Si backend envía valor_formateado se usa ese; si no, el decimal se reacomoda como texto (sin redondear ni calcular).
import { formatearDecimal } from "../../utilidades/formatoDecimal";
import type { TasaHistorialDto } from "../../tipos/tasa";

export function valorTasaParaMostrar(tasa: TasaHistorialDto, simboloDestino: string): string {
  return tasa.valor_formateado ?? `${simboloDestino} ${formatearDecimal(tasa.valor)}`;
}
