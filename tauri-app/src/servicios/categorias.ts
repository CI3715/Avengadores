import { invocar } from "./invocar";
import type {
  CategoriaNodo,
  ConfiguracionGrupoCategoria,
  InformeGastoPorCategoria,
  PresupuestoMesResumen,
  SugerenciaCategoria,
  TipoCategoria,
} from "../tipos/sugerenciasTipos";

export const CATEGORIA_OTROS_ID = "cat-otros";

// --- Categorías y subcategorías (RF-LIB-07) ---

export async function listarCategoriasJerarquicas(params?: {
  incluirArchivadas?: boolean;
}): Promise<CategoriaNodo[]> {
  return invocar<CategoriaNodo[]>("listar_categorias_jerarquicas", {
    incluirArchivadas: params?.incluirArchivadas ?? true,
  });
}

export async function crearCategoria(params: {
  nombre: string;
  tipo: TipoCategoria;
  padreId?: string | null;
}): Promise<CategoriaNodo> {
  return invocar<CategoriaNodo>("crear_categoria", {
    nombre: params.nombre,
    tipo: params.tipo,
    padreId: params.padreId ?? null,
  });
}

export async function renombrarCategoria(params: {
  categoriaId: string;
  nuevoNombre: string;
}): Promise<void> {
  return invocar<void>("renombrar_categoria", {
    categoriaId: params.categoriaId,
    nuevoNombre: params.nuevoNombre,
  });
}

export async function archivarCategoria(params: {
  categoriaId: string;
}): Promise<void> {
  return invocar<void>("archivar_categoria", {
    categoriaId: params.categoriaId,
  });
}

export async function eliminarCategoria(params: {
  categoriaId: string;
}): Promise<void> {
  return invocar<void>("eliminar_categoria", {
    categoriaId: params.categoriaId,
  });
}

// --- Presupuestos mensuales e informe (RF-PRE-01..03, RF-INF-02) ---

export async function definirPresupuestoMensual(params: {
  categoriaId: string;
  anioMes: string; // "YYYY-MM"
  montoLimite: string;
  moneda: string;
  umbralPorcentaje?: number; // default 80 (1..=99)
}): Promise<void> {
  return invocar<void>("definir_presupuesto_mensual", {
    categoriaId: params.categoriaId,
    anioMes: params.anioMes,
    montoLimite: params.montoLimite,
    moneda: params.moneda,
    umbralPorcentaje: params.umbralPorcentaje ?? 80,
  });
}

export async function quitarPresupuestoMensual(params: {
  categoriaId: string;
  anioMes: string;
}): Promise<void> {
  return invocar<void>("quitar_presupuesto_mensual", {
    categoriaId: params.categoriaId,
    anioMes: params.anioMes,
  });
}

export async function consultarPresupuestosMes(params: {
  anioMes: string;
}): Promise<PresupuestoMesResumen[]> {
  return invocar<PresupuestoMesResumen[]>("consultar_presupuestos_mes", {
    anioMes: params.anioMes,
  });
}

export async function consultarGastoPorCategoria(params: {
  fechaInicio: string;
  fechaFin: string;
  cuentaId?: string | null;
}): Promise<InformeGastoPorCategoria> {
  return invocar<InformeGastoPorCategoria>("consultar_gasto_por_categoria", {
    fechaInicio: params.fechaInicio,
    fechaFin: params.fechaFin,
    cuentaId: params.cuentaId ?? null,
  });
}

// --- Sugerencia local y categoría en grupos (RF-INF-06, RF-LIB-07) ---

export async function sugerirCategoriaLocal(params: {
  texto: string;
}): Promise<SugerenciaCategoria | null> {
  const textoLimpio = params.texto.trim();
  if (!textoLimpio) {
    return null;
  }
  return invocar<SugerenciaCategoria | null>("sugerir_categoria", {
    texto: textoLimpio,
  });
}

export async function configurarCategoriaGrupo(params: {
  grupoId: string;
  categoriaId: string;
}): Promise<ConfiguracionGrupoCategoria> {
  return invocar<ConfiguracionGrupoCategoria>("configurar_categoria_grupo", {
    grupoId: params.grupoId,
    categoriaId: params.categoriaId || CATEGORIA_OTROS_ID,
  });
}
