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
    pub saldo_inicial: Decimal,
    pub saldo_actual: Decimal,
    pub saldo_formateado: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtotalMonedaDto {
    pub moneda: String,
    pub simbolo: String,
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
