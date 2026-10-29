// tasa.ts — Interfaces espejo de los DTOs de tasas de cambio de la Entrega 4 (crates/aplicacion/src/dtos.rs).
// Una tasa dice cuántas unidades de la moneda destino vale 1 unidad de la moneda origen (ej. 1 USD = 887,00 VES).
// El valor llega como texto decimal exacto (hasta 8 decimales); nunca convertirlo a number (INV-03).

// Una tasa registrada, tal como la devuelve el núcleo
export interface TasaDto {
  id: string;
  moneda_origen: string;  // la unidad, ej. "USD"
  moneda_destino: string; // en qué se expresa, ej. "VES"
  valor: string;          // cuántas unidades de destino vale 1 de origen, ej. "887.00"
  fecha: string;          // día al que corresponde la tasa, "AAAA-MM-DD"
  fuente: string;         // de dónde salió, ej. "BCV"
  fecha_registro: string; // momento en que se anotó (formato ISO); desempata tasas del mismo día
}

// Una tasa del historial (respuesta de invoke('listar_historial_tasas')).
// El núcleo las entrega ordenadas de la vigente a la más antigua: primero la fecha más reciente y,
// si comparten fecha, la registrada más recientemente (regla del dominio, RF-CAM-03).
export interface TasaHistorialDto extends TasaDto {
  eliminada: boolean; // true si se eliminó; ya no se usa para convertir

  // ---- PROPUESTA PARA BACKEND (todavía no llegan) ----
  // Si backend los agrega con estos nombres, la interfaz los muestra sin más cambios (ver PENDIENTES-BACKEND.md).
  valor_formateado?: string;     // ej. "Bs. 887,00", sin redondear los decimales propios de la tasa
  variacion_formateada?: string; // diferencia con la tasa anterior del mismo par, ej. "+17,00 (1,95 %)"
  variacion_sube?: boolean;      // true si subió respecto a la anterior (▲), false si bajó (▼)
}

// Datos que se envían a invoke('registrar_tasa'). Las validaciones (fecha, fuente, valor, monedas distintas) las hace el núcleo
export interface RegistrarTasaPayload {
  moneda_origen: string;
  moneda_destino: string;
  valor: string; // texto con punto decimal, ej. "887.00"
  fecha: string; // "AAAA-MM-DD"
  fuente: string;
}

// Datos que se envían a invoke('eliminar_tasa'). Eliminar no modifica ningún movimiento
export interface EliminarTasaPayload {
  tasa_id: string;
}
