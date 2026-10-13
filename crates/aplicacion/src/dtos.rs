use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonedaDto {
    pub codigo: String,
    pub nombre: String,
    pub simbolo: String,
    pub decimales: u8,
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
pub struct ResumenCuentasDto {
    pub cuentas: Vec<CuentaDto>,
    pub subtotales: Vec<SubtotalMonedaDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorValidacionDto {
    pub campo: String,
    pub mensaje: String,
}

/// Formato local sin convertir dinero a coma flotante ni redondear valores inválidos.
pub(crate) fn formatear_monto(cantidad: Decimal, moneda: dominio::CodigoMoneda) -> String {
    let mut exacto = cantidad;
    exacto.rescale(u32::from(moneda.decimales()));
    let texto = exacto.to_string();
    let (entero, fraccion) = texto.split_once('.').unwrap_or((&texto, "00"));
    let mut agrupado = String::new();
    for (i, caracter) in entero.chars().enumerate() {
        if i > 0 && (entero.len() - i) % 3 == 0 {
            agrupado.push('.');
        }
        agrupado.push(caracter);
    }
    format!("{} {},{}", moneda.simbolo(), agrupado, fraccion)
}

pub(crate) fn cuenta_a_dto(cuenta: &dominio::Cuenta) -> CuentaDto {
    CuentaDto {
        id: cuenta.id.to_string(), nombre: cuenta.nombre.clone(),
        tipo: cuenta.tipo.as_str().into(), moneda: cuenta.moneda.as_str().into(),
        simbolo_moneda: cuenta.moneda.simbolo().into(),
        saldo_inicial: cuenta.saldo_inicial, saldo_actual: cuenta.saldo_actual,
        saldo_formateado: formatear_monto(cuenta.saldo_actual, cuenta.moneda),
    }
}
