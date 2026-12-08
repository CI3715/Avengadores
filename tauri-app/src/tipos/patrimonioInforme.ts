export interface PuntoComposicionPatrimonio {
  clave: string; // ID de cuenta o código de moneda
  etiqueta: string;
  montoMonedaBase: string; // Calculado en Rust (Decimal serializado)
  montoOriginal?: string;
  monedaOriginal?: string;
}

export interface PuntoEvolucionMensualPatrimonio {
  anioMes: string; // "YYYY-MM"
  fechaCierre: string; // "YYYY-MM-DD"
  patrimonioMonedaBase?: string | null;
  tasaFaltante?: {
    monedaOrigen: string;
    monedaDestino: string;
    fechaReferencia: string;
    detalle?: string;
  } | null;
}

export interface InformePatrimonioData {
  fechaInicio: string;
  fechaFin: string;
  cuentaId?: string | null;
  monedaBase: string;
  patrimonioActualMonedaBase?: string | null;
  composicion: PuntoComposicionPatrimonio[];
  evolucionMensual: PuntoEvolucionMensualPatrimonio[];
}
