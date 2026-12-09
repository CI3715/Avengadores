use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::categoria::TipoCategoria;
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fecha_contable: Option<NaiveDate>,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

impl CuentaCreada {
    /// Fecha contable de alta de la cuenta; en respaldos previos sin el campo se deduce del `timestamp`.
    pub fn fecha_alta_contable(&self) -> NaiveDate {
        self.fecha_contable
            .unwrap_or_else(|| self.timestamp.date_naive())
    }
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
    pub monto_ajuste: Monto, // Delta diferencial (+ o -) para suma directa de saldo
    pub nuevo_monto_vigente: Monto, // Valor vigente para renderizado rápido
    pub nueva_categoria_id: Option<String>,
    pub nueva_descripcion: Option<String>,
    pub nueva_fecha: Option<NaiveDate>,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

fn default_tipo_categoria() -> TipoCategoria {
    TipoCategoria::Gasto
}

/// Alejandro: Evento inmutable de creación de categoría personalizada (RF-LIB-07)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoriaCreada {
    pub id: Uuid,
    pub nombre: String,
    #[serde(default = "default_tipo_categoria")]
    pub tipo: TipoCategoria,
    #[serde(default)]
    pub padre_id: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

/// Stefano: Evento inmutable de renombre de categoría o subcategoría (RF-LIB-07, INV-04)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoriaRenombrada {
    pub id: Uuid,
    pub categoria_id: String,
    pub nuevo_nombre: String,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

/// Stefano: Evento inmutable de archivado de categoría o subcategoría (RF-LIB-07, INV-04)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoriaArchivada {
    pub id: Uuid,
    pub categoria_id: String,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

/// Stefano: Evento inmutable de eliminación de categoría o subcategoría sin movimientos ni presupuesto (RF-LIB-07, INV-04)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoriaEliminada {
    pub id: Uuid,
    pub categoria_id: String,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

/// Stefano: Evento inmutable de definición o actualización de presupuesto mensual (RF-PRE-01, INV-04)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresupuestoDefinido {
    pub id: Uuid,
    pub categoria_id: String,
    pub monto_limite: Decimal,
    pub moneda: String,
    pub umbral_porcentaje: u8,
    pub anio_mes: String,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

/// Stefano: Evento inmutable de eliminación de presupuesto mensual desde un mes dado (RF-PRE-01, INV-04)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresupuestoQuitado {
    pub id: Uuid,
    pub categoria_id: String,
    pub anio_mes: String,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

/// Stefano / Alejandro: Evento inmutable de registro de tasa de cambio (RF-CAM-03, INV-13)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TasaRegistrada {
    pub id: Uuid,
    pub moneda_origen: String,
    pub moneda_destino: String,
    pub valor: Decimal,
    pub fecha: NaiveDate,
    pub fuente: String,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

/// Stefano / Alejandro: Evento inmutable de anulación de tasa por error (RF-CAM-03, INV-13)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TasaEliminada {
    pub id: Uuid,
    pub tasa_id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

/// Stefano / Alejandro: Evento inmutable de creación de moneda personalizada (RF-CAM-01, INV-13)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonedaCreada {
    pub id: Uuid,
    pub codigo: String,
    pub nombre: String,
    pub simbolo: String,
    pub decimales: u8,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

impl MonedaCreada {
    pub fn registrar(&self) {
        crate::moneda::registrar_moneda_personalizada(&self.codigo, &self.simbolo, self.decimales);
    }
}

/// Stefano / Nazareth: Evento inmutable de cambio de moneda base del libro (RF-CAM-02, INV-13)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonedaBaseCambiada {
    pub id: Uuid,
    pub nueva_moneda_base: String,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo_evento", content = "datos")]
pub enum EventoLibro {
    GastoDeGrupoAplicado(GastoDeGrupoAplicado),
    CuentaCreada(CuentaCreada),
    MovimientoRegistrado(MovimientoRegistrado),
    MovimientoCorregido(MovimientoCorregido),
    CategoriaCreada(CategoriaCreada),
    CategoriaRenombrada(CategoriaRenombrada),
    CategoriaArchivada(CategoriaArchivada),
    CategoriaEliminada(CategoriaEliminada),
    PresupuestoDefinido(PresupuestoDefinido),
    PresupuestoQuitado(PresupuestoQuitado),
    TasaRegistrada(TasaRegistrada),
    TasaEliminada(TasaEliminada),
    MonedaCreada(MonedaCreada),
    MonedaBaseCambiada(MonedaBaseCambiada),
}

impl EventoLibro {
    pub fn id(&self) -> Uuid {
        match self {
            EventoLibro::GastoDeGrupoAplicado(e) => e.id,
            EventoLibro::CuentaCreada(e) => e.id,
            EventoLibro::MovimientoRegistrado(e) => e.id,
            EventoLibro::MovimientoCorregido(e) => e.id,
            EventoLibro::CategoriaCreada(e) => e.id,
            EventoLibro::CategoriaRenombrada(e) => e.id,
            EventoLibro::CategoriaArchivada(e) => e.id,
            EventoLibro::CategoriaEliminada(e) => e.id,
            EventoLibro::PresupuestoDefinido(e) => e.id,
            EventoLibro::PresupuestoQuitado(e) => e.id,
            EventoLibro::TasaRegistrada(e) => e.id,
            EventoLibro::TasaEliminada(e) => e.id,
            EventoLibro::MonedaCreada(e) => e.id,
            EventoLibro::MonedaBaseCambiada(e) => e.id,
        }
    }

    pub fn timestamp(&self) -> DateTime<Utc> {
        match self {
            EventoLibro::GastoDeGrupoAplicado(e) => e.timestamp,
            EventoLibro::CuentaCreada(e) => e.timestamp,
            EventoLibro::MovimientoRegistrado(e) => e.timestamp,
            EventoLibro::MovimientoCorregido(e) => e.timestamp,
            EventoLibro::CategoriaCreada(e) => e.timestamp,
            EventoLibro::CategoriaRenombrada(e) => e.timestamp,
            EventoLibro::CategoriaArchivada(e) => e.timestamp,
            EventoLibro::CategoriaEliminada(e) => e.timestamp,
            EventoLibro::PresupuestoDefinido(e) => e.timestamp,
            EventoLibro::PresupuestoQuitado(e) => e.timestamp,
            EventoLibro::TasaRegistrada(e) => e.timestamp,
            EventoLibro::TasaEliminada(e) => e.timestamp,
            EventoLibro::MonedaCreada(e) => e.timestamp,
            EventoLibro::MonedaBaseCambiada(e) => e.timestamp,
        }
    }

    pub fn dispositivo_origen(&self) -> &str {
        match self {
            EventoLibro::GastoDeGrupoAplicado(e) => &e.dispositivo_origen,
            EventoLibro::CuentaCreada(e) => &e.dispositivo_origen,
            EventoLibro::MovimientoRegistrado(e) => &e.dispositivo_origen,
            EventoLibro::MovimientoCorregido(e) => &e.dispositivo_origen,
            EventoLibro::CategoriaCreada(e) => &e.dispositivo_origen,
            EventoLibro::CategoriaRenombrada(e) => &e.dispositivo_origen,
            EventoLibro::CategoriaArchivada(e) => &e.dispositivo_origen,
            EventoLibro::CategoriaEliminada(e) => &e.dispositivo_origen,
            EventoLibro::PresupuestoDefinido(e) => &e.dispositivo_origen,
            EventoLibro::PresupuestoQuitado(e) => &e.dispositivo_origen,
            EventoLibro::TasaRegistrada(e) => &e.dispositivo_origen,
            EventoLibro::TasaEliminada(e) => &e.dispositivo_origen,
            EventoLibro::MonedaCreada(e) => &e.dispositivo_origen,
            EventoLibro::MonedaBaseCambiada(e) => &e.dispositivo_origen,
        }
    }

    pub fn tipo_str(&self) -> &'static str {
        match self {
            EventoLibro::GastoDeGrupoAplicado(_) => "GastoDeGrupoAplicado",
            EventoLibro::CuentaCreada(_) => "CuentaCreada",
            EventoLibro::MovimientoRegistrado(_) => "MovimientoRegistrado",
            EventoLibro::MovimientoCorregido(_) => "MovimientoCorregido",
            EventoLibro::CategoriaCreada(_) => "CategoriaCreada",
            EventoLibro::CategoriaRenombrada(_) => "CategoriaRenombrada",
            EventoLibro::CategoriaArchivada(_) => "CategoriaArchivada",
            EventoLibro::CategoriaEliminada(_) => "CategoriaEliminada",
            EventoLibro::PresupuestoDefinido(_) => "PresupuestoDefinido",
            EventoLibro::PresupuestoQuitado(_) => "PresupuestoQuitado",
            EventoLibro::TasaRegistrada(_) => "TasaRegistrada",
            EventoLibro::TasaEliminada(_) => "TasaEliminada",
            EventoLibro::MonedaCreada(_) => "MonedaCreada",
            EventoLibro::MonedaBaseCambiada(_) => "MonedaBaseCambiada",
        }
    }
}

/// Categoría por defecto para gastos de grupo sin categoría explícita (Entrega 9).
pub const CATEGORIA_GRUPO_POR_DEFECTO: &str = "cat-otros";

/// Cuota de grupo aplicada al libro personal.
/// Conserva el identificador del servidor para detectar reintentos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GastoDeGrupoAplicado {
    pub id: Uuid,
    pub evento_servidor_id: String,
    pub grupo_id: String,
    pub gasto_id: String,
    pub cuenta_id: Uuid,
    pub monto: Monto,
    pub descripcion: String,
    pub fecha: NaiveDate,
    pub incluye_redondeo: bool,
    #[serde(default)]
    pub categoria_id: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub dispositivo_origen: String,
}

impl GastoDeGrupoAplicado {
    /// Devuelve la categoría efectiva del gasto de grupo (`"cat-otros"` si es `None`).
    pub fn categoria_efectiva(&self) -> &str {
        self.categoria_id
            .as_deref()
            .unwrap_or(CATEGORIA_GRUPO_POR_DEFECTO)
    }
}
