// moneda.ts — Interfaz espejo de MonedaDto (crates/aplicacion/src/dtos.rs). La devuelve invoke('listar_monedas'): catálogo VES, USD, EUR, USDT (RF-CAM-01). Si cambia el DTO en Rust, actualizar aquí.
export interface MonedaDto {
  codigo: string;
  nombre: string;
  simbolo: string;
  decimales: number;
}
