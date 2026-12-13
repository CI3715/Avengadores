// errores.ts — Tipos de error que ve la interfaz. ErrorValidacionDto es el espejo del DTO de Rust (campo + mensaje); ErrorApp es lo que reciben las pantallas después de normalizar cualquier error en servicios/invocar.ts (RNF-18).

/** Espejo de ErrorValidacionDto (crates/aplicacion/src/dtos.rs). */
export interface ErrorValidacionDto {
  campo: string;
  mensaje: string;
}

/**
 * Error listo para mostrar. `campo` indica qué campo del formulario marcar
 * (ej. "nombre", "moneda", "saldo_inicial"); es null si el error es general.
 */
export interface ErrorApp {
  campo: string | null;
  mensaje: string;
  codigo?: "comando_no_disponible";
}
