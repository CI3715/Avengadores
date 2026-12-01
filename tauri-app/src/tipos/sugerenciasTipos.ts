export type TipoCategoria = "GASTO" | "INGRESO" | string;

export interface CategoriaNodo {
  id: string;
  nombre: string;
  tipo: TipoCategoria;
  padreId?: string | null;
  archivada: boolean;
  esBase?: boolean;
  tieneNombreDuplicado?: boolean;
  subcategorias?: CategoriaNodo[];
}

export type EstadoPresupuesto =
  | "EN_ORDEN"
  | "CERCA_DEL_LIMITE"
  | "EXCEDIDO"
  | "SIN_TASA";

export interface AvisoPresupuesto {
  tipo: "CERCA_DEL_LIMITE" | "EXCEDIDO";
  categoriaId: string;
  categoriaNombre: string;
  anioMes: string;
  porcentajeRedondeado?: number;
  montoExcedido?: string; // Decimal exacto serializado como string para no perder precisión
  mensaje: string;
}

export interface PresupuestoMesResumen {
  categoriaId: string;
  categoriaNombre: string;
  padreId?: string | null;
  anioMes: string;
  montoLimite: string; // Decimal exacto en moneda base
  monedaBase: string;
  umbralPorcentaje: number; // 1..=99 (default 80)
  gastadoAcumulado?: string; // Decimal exacto en moneda base
  porcentajeRedondeado?: number; // Solo para mostrar
  estado: EstadoPresupuesto;
  tasaFaltante?: {
    fechaMovimiento: string;
    monedaOrigen: string;
    monedaDestino: string;
    detalle?: string;
  };
}

export interface DesgloseSubcategoriaInforme {
  categoriaId: string;
  nombre: string;
  archivada: boolean;
  monto: string;
}

export interface FilaGastoPorCategoria {
  categoriaId: string;
  nombre: string;
  padreId?: string | null;
  archivada: boolean;
  totalCategoria: string;
  subcategorias: DesgloseSubcategoriaInforme[];
  presupuesto?: {
    montoLimite: string;
    umbralPorcentaje: number;
    estado: EstadoPresupuesto;
  };
  tasaFaltante?: boolean;
}

export interface InformeGastoPorCategoria {
  fechaInicio: string; // YYYY-MM-DD
  fechaFin: string; // YYYY-MM-DD
  cuentaId?: string | null;
  monedaBase: string;
  filas: FilaGastoPorCategoria[];
}

export type OrigenSugerencia =
  | "HISTORIAL_EXACTO"
  | "PALABRAS_EN_COMUN"
  | "DICCIONARIO_FABRICA"
  | "CORRECCION_USUARIO";

export interface SugerenciaCategoria {
  categoriaId: string;
  categoriaNombre: string;
  subcategoriaId?: string | null;
  subcategoriaNombre?: string | null;
  etiquetaCompleta: string; // Ej: "Alimentación > Mercado" o "Salud"
  motivo: string;
  origen: OrigenSugerencia;
}

export interface ConfiguracionGrupoCategoria {
  grupoId: string;
  categoriaId: string; // Default "cat-otros"
}
