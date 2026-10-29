// cuenta.ts — Interfaces espejo de los DTOs de cuentas (crates/aplicacion/src/dtos.rs) y del payload de crear_cuenta (src-tauri/src/lib.rs). Los montos llegan como string decimal exacto: nunca convertirlos a number para operar (INV-03).
import type { MovimientoDetalleDto } from "./movimiento";

/** Valores que entiende el dominio (TipoCuenta::as_str en crates/dominio/src/cuenta.rs). */
export type TipoCuenta = "efectivo" | "banco" | "billetera_digital";

// Una cuenta tal como la devuelve el núcleo en la lista de "Mis cuentas"
export interface CuentaDto {
  id: string;
  nombre: string;
  tipo: TipoCuenta;
  moneda: string;          // código, ej. "USD"; no cambia después de creada
  simbolo_moneda: string;  // ej. "$"
  saldo_inicial: string;
  saldo_actual: string;
  /** Saldo ya formateado por el núcleo, Es el que se muestra. */
  saldo_formateado: string;
}

// Suma de los saldos de todas las cuentas de una misma moneda
export interface SubtotalMonedaDto {
  moneda: string;   // código, ej. "VES"
  simbolo: string;
  total: string;
  /** Subtotal ya formateado por el núcleo, ej. "$ 420,00". Es el que se muestra. */
  total_formateado: string;
}

/** Respuesta de invoke('listar_cuentas'). Un subtotal por moneda, nunca un total entre monedas */
export interface ResumenCuentasDto {
  cuentas: CuentaDto[];
  subtotales: SubtotalMonedaDto[];

  // ---- PROPUESTA PARA BACKEND (todavía no llega) ----
  // Para el gráfico "Distribución por cuenta": qué parte del subtotal de cada moneda tiene cada cuenta.
  // Si backend lo agrega con estos nombres, el gráfico se dibuja sin más cambios (ver PENDIENTES-BACKEND.md).
  distribucion?: DistribucionMonedaDto[];
}

// Reparto del subtotal de una moneda entre sus cuentas (PROPUESTA PARA BACKEND)
export interface DistribucionMonedaDto {
  moneda: string;                      // ej. "VES"
  cuentas: ParticipacionCuentaDto[];   // una por cuenta de esa moneda con saldo positivo
}

// Porcentaje de una cuenta dentro del subtotal de su moneda (PROPUESTA PARA BACKEND)
export interface ParticipacionCuentaDto {
  cuenta_id: string;
  porcentaje: string;            // ej. "12.3"; lo calcula el núcleo (la interfaz solo lo usa para dibujar el arco)
  porcentaje_formateado: string; // ej. "12,3 %"; es el que se muestra en la leyenda
}

/** de invoke('crear_cuenta'). saldo_inicial va como texto con punto decimal */
export interface CrearCuentaPayload {
  nombre: string;
  tipo: TipoCuenta;
  moneda: string;
  saldo_inicial: string;
}

// Respuesta de invoke('obtener_detalle_cuenta'): composición matemática exacta (INV-18) y movimientos de una cuenta 
export interface DetalleCuentaDto {
  cuenta_id: string;
  nombre: string;
  tipo: TipoCuenta;
  moneda: string;
  simbolo_moneda: string;
  saldo_inicial: string;
  saldo_inicial_formateado: string;
  fecha_creacion: string;
  total_ingresos: string;
  total_ingresos_formateado: string;
  total_gastos: string;
  total_gastos_formateado: string;
  total_ajustes: string;
  total_ajustes_formateado: string;
  saldo_actual: string;
  saldo_actual_formateado: string; // saldo ya formateado por el núcleo; es el que se muestra
  movimientos: MovimientoDetalleDto[]; // del más reciente al más antiguo
}
