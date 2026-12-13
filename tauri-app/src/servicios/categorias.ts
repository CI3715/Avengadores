import { invocar } from "./invocar";
import type { CategoriaDto } from "../tipos/categoria";
import type {
  InformeGastoPorCategoria,
  PresupuestoMesResumen,
  PresupuestoVigente,
  SugerenciaCategoria,
} from "../tipos/sugerenciasTipos";

// --- Categorías y subcategorías (RF-LIB-07) ---

export async function renombrarCategoria(params: {
  categoriaId: string;
  nuevoNombre: string;
}): Promise<CategoriaDto> {
  return invocar<CategoriaDto>("renombrar_categoria", {
    categoriaId: params.categoriaId,
    nuevoNombre: params.nuevoNombre,
  });
}

export async function archivarCategoria(params: {
  categoriaId: string;
}): Promise<null> {
  return invocar<null>("archivar_categoria", {
    categoriaId: params.categoriaId,
  });
}

export async function eliminarCategoria(params: {
  categoriaId: string;
}): Promise<null> {
  return invocar<null>("eliminar_categoria", {
    categoriaId: params.categoriaId,
  });
}

// --- Presupuestos mensuales e informe (RF-PRE-01..03, RF-INF-02) ---

export async function definirPresupuestoMensual(params: {
  categoriaId: string;
  anioMes?: string | null; // "YYYY-MM"; al omitirlo Rust usa el mes vigente
  montoLimite: string;
  umbralPorcentaje?: number | null; // 1..=99; Rust usa 80 si se omite
}): Promise<PresupuestoVigente> {
  return invocar<PresupuestoVigente>("definir_presupuesto", {
    payload: {
      categoria_id: params.categoriaId,
      monto_limite: params.montoLimite,
      umbral_porcentaje: params.umbralPorcentaje,
      anio_mes: params.anioMes,
    },
  });
}

export async function quitarPresupuestoMensual(params: {
  categoriaId: string;
  anioMes?: string | null;
}): Promise<null> {
  return invocar<null>("quitar_presupuesto", {
    payload: {
      categoria_id: params.categoriaId,
      anio_mes: params.anioMes,
    },
  });
}

export async function consultarPresupuestosMes(params: {
  anioMes?: string | null;
} = {}): Promise<PresupuestoMesResumen[]> {
  return invocar<PresupuestoMesResumen[]>("consultar_presupuestos_mes", {
    anioMes: params.anioMes,
  });
}

export async function consultarGastoPorCategoria(params: {
  fechaInicio?: string | null;
  fechaFin?: string | null;
  cuentaId?: string | null;
} = {}): Promise<InformeGastoPorCategoria> {
  return invocar<InformeGastoPorCategoria>("consultar_gasto_por_categoria", {
    payload: {
      desde: params.fechaInicio,
      hasta: params.fechaFin,
      cuenta_id: params.cuentaId,
    },
  });
}

// --- Sugerencia local (RF-INF-06) ---

type SugerenciaCategoriaAnterior = Pick<SugerenciaCategoria, "motivo" | "origen"> & {
  categoriaId: string;
  categoriaNombre: string;
  subcategoriaId: string | null;
  subcategoriaNombre: string | null;
  etiquetaCompleta: string;
};

export async function sugerirCategoriaLocal(params: {
  texto: string;
}): Promise<SugerenciaCategoria | null> {
  const textoLimpio = params.texto.trim();
  if (!textoLimpio) {
    return null;
  }
  const sugerencia = await invocar<SugerenciaCategoria | SugerenciaCategoriaAnterior | null>("sugerir_categoria", {
    payload: { texto: textoLimpio },
  });
  if (!sugerencia || "categoria_id" in sugerencia) return sugerencia;

  return {
    categoria_id: sugerencia.categoriaId,
    categoria_nombre: sugerencia.categoriaNombre,
    subcategoria_id: sugerencia.subcategoriaId,
    subcategoria_nombre: sugerencia.subcategoriaNombre,
    etiqueta_completa: sugerencia.etiquetaCompleta,
    motivo: sugerencia.motivo,
    origen: sugerencia.origen,
  };
}
