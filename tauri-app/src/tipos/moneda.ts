// moneda.ts — Interfaces espejo de MonedaDto y CrearMonedaDto (crates/aplicacion/src/dtos.rs). invoke('listar_monedas') devuelve
// las monedas de fábrica (VES, USD, EUR, USDT) más las propias del usuario (RF-CAM-01). Si cambia el DTO en Rust, actualizar aquí.

// Una moneda del catálogo
export interface MonedaDto {
  codigo: string;         // ej. "USD"
  nombre: string;         // ej. "Dólar estadounidense"
  simbolo: string;        // ej. "$"
  decimales: number;      // cuántos decimales admite
  es_de_fabrica: boolean; // true en VES, USD, EUR y USDT: no se pueden modificar ni eliminar
}

// Datos que se envían a invoke('crear_moneda') para añadir una moneda propia.
// Las reglas (código de 3 a 5 letras mayúsculas y único, decimales de 0 a 8) las valida el núcleo
export interface CrearMonedaPayload {
  codigo: string;
  nombre: string;
  simbolo: string;
  decimales: number;
}
