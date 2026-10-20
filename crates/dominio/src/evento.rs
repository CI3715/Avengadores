use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::cuenta::TipoCuenta;
use crate::moneda::CodigoMoneda;
use crate::monto::Monto;
use crate::movimiento::TipoMovimiento;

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

/// Alejandro: Evento inmutable de registro de movimiento (RF-LIB-03, RF-LIB-04, INV-04)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovimientoRegistrado {
    pub id: Uuid,
    pub cuenta_id: Uuid,
    pub tipo: TipoMovimiento,
    pub monto: Monto,
    pub categoria_id: String,
    pub descripcion: String,
    pub fecha: NaiveDate,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

/// Alejandro: Evento inmutable de corrección con delta de ajuste (RF-LIB-06, INV-04, INV-05)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovimientoCorregido {
    pub id: Uuid,
    pub cuenta_id: Uuid,
    pub movimiento_original_id: Uuid,
    pub monto_ajuste: Monto,          // Delta diferencial (+ o -) para suma directa de saldo
    pub nuevo_monto_vigente: Monto,   // Valor vigente para renderizado rápido
    pub nueva_categoria_id: Option<String>,
    pub nueva_descripcion: Option<String>,
    pub nueva_fecha: Option<NaiveDate>,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

/// Alejandro: Evento inmutable de creación de categoría personalizada (RF-LIB-07)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoriaCreada {
    pub id: Uuid,
    pub nombre: String,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo_evento", content = "datos")]
pub enum EventoLibro {
    CuentaCreada(CuentaCreada),
    MovimientoRegistrado(MovimientoRegistrado),
    MovimientoCorregido(MovimientoCorregido),
    CategoriaCreada(CategoriaCreada),
}

impl EventoLibro {
    pub fn id(&self) -> Uuid {
        match self {
            EventoLibro::CuentaCreada(e) => e.id,
            EventoLibro::MovimientoRegistrado(e) => e.id,
            EventoLibro::MovimientoCorregido(e) => e.id,
            EventoLibro::CategoriaCreada(e) => e.id,
        }
    }

    pub fn timestamp(&self) -> DateTime<Utc> {
        match self {
            EventoLibro::CuentaCreada(e) => e.timestamp,
            EventoLibro::MovimientoRegistrado(e) => e.timestamp,
            EventoLibro::MovimientoCorregido(e) => e.timestamp,
            EventoLibro::CategoriaCreada(e) => e.timestamp,
        }
    }

    pub fn dispositivo_origen(&self) -> &str {
        match self {
            EventoLibro::CuentaCreada(e) => &e.dispositivo_origen,
            EventoLibro::MovimientoRegistrado(e) => &e.dispositivo_origen,
            EventoLibro::MovimientoCorregido(e) => &e.dispositivo_origen,
            EventoLibro::CategoriaCreada(e) => &e.dispositivo_origen,
        }
    }

    pub fn tipo_str(&self) -> &'static str {
        match self {
            EventoLibro::CuentaCreada(_) => "CuentaCreada",
            EventoLibro::MovimientoRegistrado(_) => "MovimientoRegistrado",
            EventoLibro::MovimientoCorregido(_) => "MovimientoCorregido",
            EventoLibro::CategoriaCreada(_) => "CategoriaCreada",
        }
    }
}
