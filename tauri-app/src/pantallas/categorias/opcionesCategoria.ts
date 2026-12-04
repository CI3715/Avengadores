import type { CategoriaDto, TipoCategoria } from "../../tipos/categoria";

// El selector muestra la jerarquía, pero conserva el identificador que espera Rust.
export function opcionesCategoria(categorias: CategoriaDto[], tipo: TipoCategoria) {
  const activas = categorias.filter((categoria) => categoria.tipo === tipo && !categoria.archivada);
  const porId = new Map(activas.map((categoria) => [categoria.id, categoria]));
  const hijasPorPadre = new Map<string, CategoriaDto[]>();
  const raices: CategoriaDto[] = [];

  for (const categoria of activas) {
    const padre = categoria.padre_id;
    if (padre && porId.has(padre)) {
      const hijas = hijasPorPadre.get(padre) ?? [];
      hijas.push(categoria);
      hijasPorPadre.set(padre, hijas);
    } else {
      raices.push(categoria);
    }
  }

  return raices.flatMap((raiz) => [
    { id: raiz.id, etiqueta: raiz.nombre },
    ...(hijasPorPadre.get(raiz.id) ?? []).map((hija) => ({
      id: hija.id,
      etiqueta: `${raiz.nombre} › ${hija.nombre}`,
    })),
  ]);
}
