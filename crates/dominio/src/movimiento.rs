use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::monto::Monto;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TipoMovimiento {
    Ingreso,
    Gasto,
}

impl TipoMovimiento {
    pub fn as_str(&self) -> &'static str {
        match self {
            TipoMovimiento::Ingreso => "Ingreso",
            TipoMovimiento::Gasto => "Gasto",
        }
    }
}

impl std::fmt::Display for TipoMovimiento {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Movimiento {
    pub id: Uuid,
    pub cuenta_id: Uuid,
    pub tipo: TipoMovimiento,
    pub monto_original: Monto,
    pub monto_vigente: Monto,
    pub categoria_id: String,
    pub descripcion: String,
    pub fecha: NaiveDate,
    pub corregido: bool,
    pub timestamp: DateTime<Utc>,
}
