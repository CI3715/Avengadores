type PresupuestoExcedido = { Excedido: { monto_excedido: string } };

export type EstadoPresupuesto =
  | "EnOrden"
  | "CercaDelLimite"
  | PresupuestoExcedido;

export interface AvisoPresupuesto {
  categoria_id: string;
  nombre_categoria: string;
  anio_mes: string;
  moneda: string;
  aviso: "CercaDelLimite" | PresupuestoExcedido;
}

export interface PresupuestoVigente {
  categoria_id: string;
  monto_limite: string;
  moneda: string;
  umbral_porcentaje: number;
  anio_mes_inicio: string;
}

export interface PresupuestoMesResumen {
  categoria_id: string;
  nombre_categoria: string;
  padre_id: string | null;
  archivada: boolean;
  anio_mes: string;
  moneda: string;
  monto_limite: string;
  umbral_porcentaje: number;
  gastado: string | null;
  porcentaje: number | null;
  estado: EstadoPresupuesto | null;
  tasas_faltantes: string[];
}

export interface FilaGastoPorCategoria {
  categoria_id: string;
  nombre: string;
  padre_id: string | null;
  archivada: boolean;
  gasto_directo: string | null;
  gasto_con_subcategorias: string | null;
  tasas_faltantes: string[];
  presupuesto: PresupuestoMesResumen | null;
}

export interface InformeGastoPorCategoria {
  desde: string; // YYYY-MM-DD
  hasta: string; // YYYY-MM-DD
  cuenta_id: string | null;
  moneda: string;
  total_gastos: string | null;
  tasas_faltantes: string[];
  categorias: FilaGastoPorCategoria[];
}

export type OrigenSugerencia =
  | "HISTORIAL_EXACTO"
  | "PALABRAS_EN_COMUN"
  | "DICCIONARIO_FABRICA"
  | "CORRECCION_USUARIO";

export interface SugerenciaCategoria {
  categoriaId: string;
  categoriaNombre: string;
  subcategoriaId: string | null;
  subcategoriaNombre: string | null;
  etiquetaCompleta: string; // Ej: "Alimentación > Mercado" o "Salud"
  motivo: string;
  origen: OrigenSugerencia;
}

export interface ConfiguracionGrupoCategoria {
  grupoId: string;
  categoriaId: string; // Default "cat-otros"
}
