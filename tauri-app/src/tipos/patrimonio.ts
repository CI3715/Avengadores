// patrimonio.ts — Interfaces espejo de los DTOs del patrimonio consolidado (Entrega 4, crates/aplicacion/src/dtos.rs).
// Responde a invoke('consultar_patrimonio'): saldos, subtotales por moneda y total en la moneda base (RF-INF-01, RF-CAM-04).
// Todos los cálculos (conversión, tasa vigente, inversa y redondeo) los hace el núcleo; aquí solo se muestran.
import type { SubtotalMonedaDto, TipoCuenta } from "./cuenta";

// Saldo de una cuenta en su propia moneda, a la fecha consultada
export interface CuentaPatrimonioDto {
  cuenta_id: string;
  nombre: string;
  moneda: string;
  simbolo_moneda: string;
  saldo: string;
  saldo_formateado: string; // ej. "$ 200,00"; es el que se muestra

  // ---- Conversión de esta cuenta a la moneda base (la calcula el núcleo) ----
  tipo?: TipoCuenta;                     // para el ícono y "Efectivo · VES"
  saldo_convertido_formateado?: string;  // saldo en la moneda base, ej. "Bs. 177.400,00"; ausente si falta la tasa
  tasa_usada_formateada?: string;        // ej. "1 USD = 887,00 VES"; ausente si la cuenta ya está en la moneda base
  tasa_usada_detalle?: string;           // fecha y fuente, ej. "2026-10-26 · BCV" (el núcleo aún envía la fecha en formato ISO)
  falta_tasa?: boolean;                  // true si no hay tasa para convertir esta cuenta
}

// Tasa que el núcleo usó para convertir una moneda a la moneda base
export interface TasaUtilizadaDto {
  par: string;         // texto armado por el núcleo, ej. "1 USD = 887.00 VES"
  valor: string;       // factor aplicado (si es inversa, ya viene como 1 ÷ valor)
  fecha: string;       // fecha de la tasa, "AAAA-MM-DD"
  fuente: string;      // ej. "BCV"
  es_inversa: boolean; // true si se usó la tasa en sentido contrario (de la base a esa moneda)

  // ---- Datos extra del núcleo ----
  tasa_id?: string;          // id de la tasa usada, para marcarla "Usada en tu patrimonio" en la pantalla de tasas
  par_formateado?: string;   // ej. "1 USD = 887,00 VES" con formato local (hoy `par` trae el decimal sin formato)
}

// Par que falta para poder consolidar
export interface TasaFaltanteDto {
  moneda_origen: string;  // ej. "USDT"
  moneda_destino: string; // la moneda base, ej. "USD"
}

// Respuesta completa de invoke('consultar_patrimonio')
export interface PatrimonioDto {
  fecha_consulta: string; // "AAAA-MM-DD"
  moneda_base: string;    // ej. "VES"
  cuentas: CuentaPatrimonioDto[];
  subtotales: SubtotalMonedaDto[]; // uno por moneda; nunca se suman entre sí sin tasa (INV-02)
  tasas_utilizadas: TasaUtilizadaDto[];
  total_consolidado: string | null;            // null si falta alguna tasa
  total_consolidado_formateado: string | null; // ej. "Bs. 316.100,00"; null si falta alguna tasa
  tasa_faltante_aviso: string | null;          // texto que nombra el par que falta; null si no falta ninguna

  // ---- Pares que faltan, separados en origen y destino ----
  tasas_faltantes?: TasaFaltanteDto[]; // pares que faltan, para abrir "Registrar tasa de cambio" con el par ya elegido
}

export interface FiltrosInformeMensual {
  desde?: string;
  hasta?: string;
  cuenta_id?: string;
}

export interface RangoInformeMensual {
  desde: string;
  hasta: string;
  cuenta_id: string | null;
  moneda_base: string;
  hay_datos: boolean;
}

export interface PuntoEvolucionPatrimonioDto {
  mes: string;
  fecha_cierre: string;
  patrimonio_total: string | null;
  patrimonio_formateado?: string;
  tasas_faltantes: string[];
}

export interface EvolucionPatrimonioDto extends RangoInformeMensual {
  puntos: PuntoEvolucionPatrimonioDto[];
}

export interface MesEvolucionDto {
  mes: string;
  ingresos: string | null;
  gastos: string | null;
  resultado_neto: string | null;
  ingresos_formateado?: string;
  gastos_formateado?: string;
  resultado_neto_formateado?: string;
  tasas_faltantes: string[];
}

export interface EvolucionMensualDto extends RangoInformeMensual {
  meses: MesEvolucionDto[];
}
