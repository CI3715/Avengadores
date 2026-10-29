// patrimonio.ts — Interfaces espejo de los DTOs del patrimonio consolidado (Entrega 4, crates/aplicacion/src/dtos.rs).
// Responde a invoke('consultar_patrimonio'): saldos, subtotales por moneda y total en la moneda base (RF-INF-01, RF-CAM-04).
// Todos los cálculos (conversión, tasa vigente, inversa y redondeo) los hace el núcleo; aquí solo se muestran.
import type { SubtotalMonedaDto } from "./cuenta";

// Saldo de una cuenta en su propia moneda, a la fecha consultada
export interface CuentaPatrimonioDto {
  cuenta_id: string;
  nombre: string;
  moneda: string;
  simbolo_moneda: string;
  saldo: string;
  saldo_formateado: string; // ej. "$ 200,00"; es el que se muestra
}

// Tasa que el núcleo usó para convertir una moneda a la moneda base
export interface TasaUtilizadaDto {
  par: string;         // texto armado por el núcleo, ej. "1 USD = 887.00 VES"
  valor: string;       // factor aplicado (si es inversa, ya viene como 1 ÷ valor)
  fecha: string;       // fecha de la tasa, "AAAA-MM-DD"
  fuente: string;      // ej. "BCV"
  es_inversa: boolean; // true si se usó la tasa en sentido contrario (de la base a esa moneda)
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
}
