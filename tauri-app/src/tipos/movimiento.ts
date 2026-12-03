// movimiento.ts — Interfaces espejo de los DTOs de movimientos de la Entrega 3 (crates/aplicacion/src/dtos.rs): registrar, corregir y detalle.
// Fechas en formato "AAAA-MM-DD"; montos como texto decimal exacto, nunca number (INV-03).

import type { AvisoPresupuesto } from "./sugerenciasTipos";

// Tipos de movimiento que entiende el dominio (TipoMovimiento en crates/dominio/src/movimiento.rs)
export type TipoMovimiento = "Ingreso" | "Gasto";

// Datos que se envían a invoke('registrar_movimiento') para anotar un gasto o un ingreso
export interface RegistrarMovimientoPayload {
  cuenta_id: string;
  tipo_movimiento: TipoMovimiento;
  monto: string;        // texto con punto decimal, ej. "50.00"
  moneda: string;       // siempre la moneda de la cuenta; el usuario no la elige
  categoria_id: string;
  descripcion: string;  // la nota opcional; vacía si no se escribió
  fecha: string;        // "AAAA-MM-DD"
}

// Datos que se envían a invoke('corregir_movimiento'). Siempre se corrige el movimiento original, nunca un ajuste
export interface CorregirMovimientoPayload {
  cuenta_id: string;
  movimiento_original_id: string;
  nuevo_monto: string;  // el monto correcto; "0" si el movimiento no debió existir
  nueva_categoria_id?: string | null;
  nueva_descripcion?: string | null;
  nueva_fecha?: string | null;
}

// Un movimiento o ajuste tal como lo devuelve el núcleo en el detalle de la cuenta
export interface MovimientoDetalleDto {
  avisos_presupuesto: AvisoPresupuesto[];
  advertencia_presupuesto: string | null;
  id: string;
  cuenta_id: string;
  tipo: TipoMovimiento | "Ajuste";
  monto_vigente: string;
  monto_formateado: string; // monto original formateado por el núcleo
  monto_vigente_formateado: string | null; // valor vigente actualizado (si fue corregido)
  categoria_id: string;
  categoria_nombre: string;
  descripcion: string;
  fecha: string;            // fecha contable "AAAA-MM-DD"
  corregido: boolean;       // true si el movimiento tiene al menos un ajuste
  fecha_registro: string;   // momento en que se anotó (formato ISO)
  movimiento_original_id: string | null; // presente si es un ajuste contable

  // Entrega 7: true si es tu parte de un gasto de grupo que llegó al sincronizar (evento GastoDeGrupoAplicado).
  // No se puede corregir: la interfaz no ofrece "Corregir" y el núcleo rechaza cualquier intento.
  // En ese caso descripcion trae "Nombre del grupo · Concepto del gasto" y monto_formateado es solo tu parte.
  es_de_grupo: boolean;
  grupo_id: string | null; // grupo del gasto; null si no es de grupo
}
