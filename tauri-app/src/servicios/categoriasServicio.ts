// categoriasServicio.ts — Llamadas al núcleo para el catálogo de categorías: listar las de fábrica y las del usuario, y crear una nueva (RF-LIB-07).
import { invocar } from "./invocar";
import type { CategoriaDto, CrearCategoriaPayload } from "../tipos/categoria";

// Los selectores existentes cargan solo categorías activas por defecto.
export function listarCategorias(incluirArchivadas = false): Promise<CategoriaDto[]> {
  return invocar<CategoriaDto[]>("listar_categorias", { incluirArchivadas });
}

// Crea una categoría personalizada. Si el nombre está vacío o repetido, el núcleo lo rechaza
export function crearCategoria(payload: CrearCategoriaPayload): Promise<CategoriaDto> {
  return invocar<CategoriaDto>("crear_categoria", { payload });
}
