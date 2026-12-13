use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonedaDto {
    pub codigo: String,
    pub nombre: String,
    pub simbolo: String,
    pub decimales: u8,
    #[serde(default)]
    pub es_de_fabrica: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CuentaDto {
    pub id: String,
    pub nombre: String,
    pub tipo: String,
    pub moneda: String,
    pub simbolo_moneda: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub saldo_inicial: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub saldo_actual: Decimal,
    pub saldo_formateado: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtotalMonedaDto {
    pub moneda: String,
    pub simbolo: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub total: Decimal,
    pub total_formateado: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParticipacionCuentaDto {
    pub cuenta_id: String,
    pub porcentaje: String,
    pub porcentaje_formateado: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistribucionMonedaDto {
    pub moneda: String,
    pub cuentas: Vec<ParticipacionCuentaDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumenCuentasDto {
    pub cuentas: Vec<CuentaDto>,
    pub subtotales: Vec<SubtotalMonedaDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distribucion: Option<Vec<DistribucionMonedaDto>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorValidacionDto {
    pub campo: String,
    pub mensaje: String,
}

// -------------------------------------------------------------
// DTOs para Entrega 3: Movimientos, Correcciones y Categorías
// -------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistrarMovimientoDto {
    pub cuenta_id: String,
    pub tipo_movimiento: String, // "Ingreso" o "Gasto"
    #[serde(with = "rust_decimal::serde::str")]
    pub monto: Decimal,
    pub moneda: String,
    pub categoria_id: String,
    pub descripcion: String,
    pub fecha: NaiveDate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorregirMovimientoDto {
    pub cuenta_id: String,
    pub movimiento_original_id: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub nuevo_monto: Decimal,
    pub nueva_categoria_id: Option<String>,
    pub nueva_descripcion: Option<String>,
    pub nueva_fecha: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrearCategoriaDto {
    pub nombre: String,
    /// "ingreso" o "gasto". Si se omite en una subcategoría, hereda el del padre.
    #[serde(default)]
    pub tipo: String,
    #[serde(default)]
    pub padre_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoriaDto {
    pub id: String,
    pub nombre: String,
    pub es_personalizada: bool,
    pub tipo: String,
    #[serde(default)]
    pub padre_id: Option<String>,
    #[serde(default)]
    pub archivada: bool,
    #[serde(default)]
    pub tiene_nombre_duplicado: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovimientoDetalleDto {
    #[serde(default)]
    pub avisos_presupuesto: Vec<crate::casos_de_uso::gestionar_presupuestos::AvisoPresupuestoDto>,
    #[serde(default)]
    pub advertencia_presupuesto: Option<String>,
    pub id: String,
    pub cuenta_id: String,
    pub tipo: String, // "Ingreso", "Gasto" o "Ajuste"
    #[serde(with = "rust_decimal::serde::str")]
    pub monto_vigente: Decimal,
    pub monto_formateado: String,
    #[serde(default)]
    pub monto_vigente_formateado: Option<String>,
    pub categoria_id: String,
    pub categoria_nombre: String,
    pub descripcion: String,
    pub fecha: NaiveDate,
    pub corregido: bool,
    pub fecha_registro: String,
    #[serde(default)]
    pub movimiento_original_id: Option<String>,
    #[serde(default)]
    pub es_de_grupo: bool,
    #[serde(default)]
    pub grupo_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetalleCuentaDto {
    pub cuenta_id: String,
    pub nombre: String,
    pub tipo: String,
    pub moneda: String,
    pub simbolo_moneda: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub saldo_inicial: Decimal,
    pub saldo_inicial_formateado: String,
    pub fecha_creacion: NaiveDate,
    #[serde(with = "rust_decimal::serde::str")]
    pub total_ingresos: Decimal,
    pub total_ingresos_formateado: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub total_gastos: Decimal,
    pub total_gastos_formateado: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub total_ajustes: Decimal,
    pub total_ajustes_formateado: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub saldo_actual: Decimal,
    pub saldo_actual_formateado: String,
    pub movimientos: Vec<MovimientoDetalleDto>,
}

/// Formato local sin convertir dinero a coma flotante ni redondear valores inválidos.
pub fn formatear_monto(cantidad: Decimal, moneda: dominio::CodigoMoneda) -> String {
    crate::soporte_entrega4::formatear(cantidad, &moneda.simbolo(), moneda.decimales())
}

pub(crate) fn cuenta_a_dto(cuenta: &dominio::Cuenta) -> CuentaDto {
    CuentaDto {
        id: cuenta.id.to_string(),
        nombre: cuenta.nombre.clone(),
        tipo: cuenta.tipo.as_str().into(),
        moneda: cuenta.moneda.as_str().into(),
        simbolo_moneda: cuenta.moneda.simbolo().into(),
        saldo_inicial: cuenta.saldo_inicial,
        saldo_actual: cuenta.saldo_actual,
        saldo_formateado: formatear_monto(cuenta.saldo_actual, cuenta.moneda),
    }
}

// -------------------------------------------------------------
// DTOs para Entrega 4: Tasas de Cambio (RF-CAM-03, RF-CAM-06)
// -------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistrarTasaDto {
    pub moneda_origen: String,
    pub moneda_destino: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub valor: Decimal,
    pub fecha: NaiveDate,
    pub fuente: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EliminarTasaDto {
    pub tasa_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TasaDto {
    pub id: String,
    pub moneda_origen: String,
    pub moneda_destino: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub valor: Decimal,
    pub fecha: NaiveDate,
    pub fuente: String,
    pub fecha_registro: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrearMonedaDto {
    pub codigo: String,
    pub nombre: String,
    pub simbolo: String,
    pub decimales: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CambiarMonedaBaseDto {
    pub nueva_moneda_base: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TasaFaltanteDto {
    pub moneda_origen: String,
    pub moneda_destino: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CuentaPatrimonioDto {
    pub cuenta_id: String,
    pub nombre: String,
    pub moneda: String,
    pub simbolo_moneda: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub saldo: Decimal,
    pub saldo_formateado: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tipo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saldo_convertido_formateado: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasa_usada_formateada: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasa_usada_detalle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub falta_tasa: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TasaUtilizadaDto {
    pub par: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub valor: Decimal,
    pub fecha: NaiveDate,
    pub fuente: String,
    pub es_inversa: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasa_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub par_formateado: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatrimonioDto {
    pub fecha_consulta: NaiveDate,
    pub moneda_base: String,
    pub cuentas: Vec<CuentaPatrimonioDto>,
    pub subtotales: Vec<SubtotalMonedaDto>,
    pub tasas_utilizadas: Vec<TasaUtilizadaDto>,
    #[serde(default)]
    pub total_consolidado: Option<Decimal>,
    pub total_consolidado_formateado: Option<String>,
    pub tasa_faltante_aviso: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasas_faltantes: Option<Vec<TasaFaltanteDto>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TasaHistorialDto {
    #[serde(flatten)]
    pub tasa: TasaDto,
    pub eliminada: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valor_formateado: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variacion_formateada: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variacion_sube: Option<bool>,
}

// -------------------------------------------------------------
// DTOs para Entrega 8: Respaldo, Exportación e Importación
// -------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurarExportacionDto {
    pub frase_de_paso: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultadoExportacionDto {
    pub bytes: Vec<u8>,
    pub cifrado: bool,
    pub cantidad_eventos: usize,
    pub fecha_exportacion: String,
    pub formato_version: String,
    pub advertencia: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportarLibroDto {
    pub bytes: Vec<u8>,
    pub frase_de_paso: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColisionImportacionDto {
    pub id: String,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumenImportacionDto {
    pub nuevos: usize,
    pub repetidos: usize,
    pub rechazados: Vec<ColisionImportacionDto>,
    pub mensaje_resumen: String,
}

// -------------------------------------------------------------
// DTOs para Entrega 10: Informes de Evolución Mensual
// -------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConsultaInformeRangoDto {
    #[serde(default)]
    pub desde: Option<NaiveDate>,
    #[serde(default)]
    pub hasta: Option<NaiveDate>,
    #[serde(default)]
    pub cuenta_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PuntoPatrimonioMensualDto {
    pub mes: String,
    pub fecha_cierre: NaiveDate,
    pub patrimonio_total: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patrimonio_formateado: Option<String>,
    pub tasas_faltantes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvolucionPatrimonioDto {
    pub desde: NaiveDate,
    pub hasta: NaiveDate,
    pub cuenta_id: Option<String>,
    pub moneda_base: String,
    pub hay_datos: bool,
    pub puntos: Vec<PuntoPatrimonioMensualDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MesEvolucionDto {
    pub mes: String,
    pub ingresos: Option<Decimal>,
    pub gastos: Option<Decimal>,
    pub resultado_neto: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ingresos_formateado: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gastos_formateado: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resultado_neto_formateado: Option<String>,
    pub tasas_faltantes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvolucionMensualDto {
    pub desde: NaiveDate,
    pub hasta: NaiveDate,
    pub cuenta_id: Option<String>,
    pub moneda_base: String,
    pub hay_datos: bool,
    pub meses: Vec<MesEvolucionDto>,
}
