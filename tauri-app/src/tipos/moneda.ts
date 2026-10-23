// moneda.ts — Interfaz espejo de MonedaDto (crates/aplicacion/src/dtos.rs). La devuelve invoke('listar_monedas'): catálogo VES, USD, EUR, USDT (RF-CAM-01). Si cambia el DTO en Rust, actualizar aquí.

// Una moneda del catálogo
export interface MonedaDto {
  codigo: string;    // ej. "USD"
  nombre: string;    // ej. "Dólar estadounidense"
  simbolo: string;   // ej. "$"
  decimales: number; // cuántos decimales admite (2 en todas las del catálogo)
}
