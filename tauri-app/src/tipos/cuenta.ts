// cuenta.ts — Interfaces espejo de los DTOs de cuentas (crates/aplicacion/src/dtos.rs) y del payload de crear_cuenta (src-tauri/src/lib.rs). Los montos llegan como string decimal exacto: nunca convertirlos a number para operar (INV-03).
import type { MovimientoDetalleDto } from "./movimiento";

/** Valores que entiende el dominio (TipoCuenta::as_str en crates/dominio/src/cuenta.rs). */
export type TipoCuenta = "efectivo" | "banco" | "billetera_digital";

export interface CuentaDto {
  id: string;
  nombre: string;
  tipo: TipoCuenta;
  moneda: string;
  simbolo_moneda: string;
  saldo_inicial: string;
  saldo_actual: string;
  /** Saldo ya formateado por el núcleo, ej. "Bs. 1.250,50". Es el que se muestra. */
  saldo_formateado: string;
}

export interface SubtotalMonedaDto {
  moneda: string;
  simbolo: string;
  total: string;
  /** Subtotal ya formateado por el núcleo, ej. "$ 420,00". Es el que se muestra. */
  total_formateado: string;
}

/** Respuesta de invoke('listar_cuentas'). Un subtotal por moneda, nunca un total entre monedas (INV-02). */
export interface ResumenCuentasDto {
  cuentas: CuentaDto[];
  subtotales: SubtotalMonedaDto[];
}

/** Argumento `payload` de invoke('crear_cuenta'). saldo_inicial va como texto con punto decimal, ej. "10.55". */
export interface CrearCuentaPayload {
  nombre: string;
  tipo: TipoCuenta;
  moneda: string;
  saldo_inicial: string;
}

// Respuesta de invoke('obtener_detalle_cuenta'): saldo actual y movimientos de una cuenta (RF-LIB-09).
// Pendiente de backend: aún no trae la composición (saldo inicial, total ingresos, gastos y ajustes).
export interface DetalleCuentaDto {
  cuenta_id: string;
  nombre: string;
  tipo: TipoCuenta;
  moneda: string;
  simbolo_moneda: string;
  saldo_actual: string;
  saldo_actual_formateado: string; // saldo ya formateado por el núcleo; es el que se muestra
  movimientos: MovimientoDetalleDto[]; // del más reciente al más antiguo
}
