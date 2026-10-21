// tiposCuenta.ts — Textos que se muestran para cada tipo de cuenta, en el orden del selector del formulario. Solo presentación: los valores válidos los define el dominio (TipoCuenta en crates/dominio/src/cuenta.rs).
import type { TipoCuenta } from "../../tipos/cuenta";

export const TIPOS_CUENTA: { valor: TipoCuenta; etiqueta: string }[] = [
  { valor: "efectivo", etiqueta: "Efectivo" },
  { valor: "banco", etiqueta: "Banco" },
  { valor: "billetera_digital", etiqueta: "Billetera digital" },
];

export function etiquetaTipoCuenta(tipo: string): string {
  return TIPOS_CUENTA.find((t) => t.valor === tipo)?.etiqueta ?? tipo;
}
