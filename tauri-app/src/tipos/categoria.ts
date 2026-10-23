// categoria.ts — Interfaces espejo de CategoriaDto y CrearCategoriaDto (crates/aplicacion/src/dtos.rs).
// Las usan invoke('listar_categorias') e invoke('crear_categoria') (RF-LIB-07).
// Pendiente de backend: el DTO aún no indica si la categoría es de gasto o de ingreso.

// Una categoría del catálogo: las de fábrica más las que creó el usuario
export interface CategoriaDto {
  id: string;
  nombre: string;
  es_personalizada: boolean; // true si la creó el usuario
}

// Datos que se envían a invoke('crear_categoria')
export interface CrearCategoriaPayload {
  nombre: string;
}
