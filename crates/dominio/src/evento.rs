use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::cuenta::TipoCuenta;
use crate::moneda::CodigoMoneda;

/// Alejandro: Evento inmutable de creación de cuenta (INV-13)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CuentaCreada {
    pub id: Uuid,
    pub cuenta_id: Uuid,
    pub nombre: String,
    pub tipo: TipoCuenta,
    pub moneda: CodigoMoneda,
    pub saldo_inicial: Decimal,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo_evento", content = "datos")]
pub enum EventoLibro {
    CuentaCreada(CuentaCreada),
}

impl EventoLibro {
    pub fn id(&self) -> Uuid {
        match self {
            EventoLibro::CuentaCreada(e) => e.id,
        }
    }

    pub fn timestamp(&self) -> DateTime<Utc> {
        match self {
            EventoLibro::CuentaCreada(e) => e.timestamp,
        }
    }

    pub fn dispositivo_origen(&self) -> &str {
        match self {
            EventoLibro::CuentaCreada(e) => &e.dispositivo_origen,
        }
    }
}
