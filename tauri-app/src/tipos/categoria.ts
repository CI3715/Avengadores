// categoria.ts — Interfaces espejo de CategoriaDto y CrearCategoriaDto (crates/aplicacion/src/dtos.rs).
// Las usan invoke('listar_categorias') e invoke('crear_categoria') (RF-LIB-07).
// Cada categoría es de gasto o de ingreso; el núcleo rechaza un movimiento con una categoría del otro tipo.

// Valores que entiende el núcleo para el tipo de una categoría
export type TipoCategoria = "gasto" | "ingreso";

// Una categoría del catálogo: las de fábrica más las que creó el usuario
export interface CategoriaDto {
  id: string;
  nombre: string;
  es_personalizada: boolean; // true si la creó el usuario
  tipo: TipoCategoria;
  padre_id: string | null;
  archivada: boolean;
  tiene_nombre_duplicado: boolean;
}

// Si se omite el tipo de una subcategoría, Rust lo hereda del padre.
export interface CrearCategoriaPayload {
  nombre: string;
  tipo?: TipoCategoria;
  padre_id?: string | null;
}
