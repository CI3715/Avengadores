use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errores::ErrorDominio;
use crate::evento::MovimientoCorregido;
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

/// Entidad Movimiento (INV-04: inmutable en su estructura histórica)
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

impl Movimiento {
    /// Crea una nueva entidad Movimiento validando reglas de dominio (RF-LIB-03).
    #[allow(clippy::too_many_arguments)]
    pub fn nuevo(
        id: Uuid,
        cuenta_id: Uuid,
        tipo: TipoMovimiento,
        monto: Monto,
        categoria_id: String,
        descripcion: String,
        fecha: NaiveDate,
        timestamp: DateTime<Utc>,
    ) -> Result<Self, ErrorDominio> {
        // Validación: monto estrictamente positivo al registrar (RF-LIB-03)
        if monto.cantidad <= Decimal::ZERO {
            return Err(ErrorDominio::MontoInvalido {
                campo: "monto",
                mensaje: "El monto del movimiento debe ser mayor que cero.".to_string(),
            });
        }

        let cat_trim = categoria_id.trim();
        if cat_trim.is_empty() {
            return Err(ErrorDominio::CategoriaInvalida {
                campo: "categoria",
                mensaje: "Selecciona una categoría válida para el movimiento.".to_string(),
            });
        }

        Ok(Self {
            id,
            cuenta_id,
            tipo,
            monto_original: monto,
            monto_vigente: monto,
            categoria_id: cat_trim.to_string(),
            descripcion: descripcion.trim().to_string(),
            fecha,
            corregido: false,
            timestamp,
        })
    }

    /// Cálculo matemático del ajuste contable diferencial (Sección 2.2 / INV-05).
    ///
    /// - Gasto: si un gasto de $500 se corrige a $50, el ajuste es +$450 a favor de la cuenta.
    /// - Ingreso: si un ingreso de $200 se corrige a $300, el ajuste es +$100 a favor de la cuenta.
    /// - Cancelación: si se corrige a 0, el ajuste compensa por completo el movimiento.
    pub fn calcular_ajuste(
        tipo: TipoMovimiento,
        monto_actual_vigente: Monto,
        nuevo_monto: Monto,
    ) -> Result<Monto, ErrorDominio> {
        if monto_actual_vigente.moneda != nuevo_monto.moneda {
            return Err(ErrorDominio::MonedasDistintas {
                de: monto_actual_vigente.moneda.as_str().to_string(),
                a: nuevo_monto.moneda.as_str().to_string(),
            });
        }

        if nuevo_monto.cantidad < Decimal::ZERO {
            return Err(ErrorDominio::MontoInvalido {
                campo: "monto",
                mensaje: "El nuevo monto del movimiento no puede ser negativo.".to_string(),
            });
        }

        let delta = match tipo {
            TipoMovimiento::Gasto => monto_actual_vigente.cantidad - nuevo_monto.cantidad,
            TipoMovimiento::Ingreso => nuevo_monto.cantidad - monto_actual_vigente.cantidad,
        };

        Ok(Monto {
            cantidad: delta,
            moneda: monto_actual_vigente.moneda,
        })
    }

    /// Genera un evento inmutable MovimientoCorregido sin alterar el movimiento original (INV-04).
    #[allow(clippy::too_many_arguments)]
    pub fn crear_evento_correccion(
        &self,
        correccion_id: Uuid,
        nuevo_monto: Monto,
        nueva_categoria_id: Option<String>,
        nueva_descripcion: Option<String>,
        nueva_fecha: Option<NaiveDate>,
        timestamp: DateTime<Utc>,
        dispositivo_origen: String,
    ) -> Result<MovimientoCorregido, ErrorDominio> {
        let monto_ajuste = Self::calcular_ajuste(self.tipo, self.monto_vigente, nuevo_monto)?;

        Ok(MovimientoCorregido {
            id: correccion_id,
            cuenta_id: self.cuenta_id,
            movimiento_original_id: self.id,
            monto_ajuste,
            nuevo_monto_vigente: nuevo_monto,
            nueva_categoria_id,
            nueva_descripcion,
            nueva_fecha,
            timestamp,
            dispositivo_origen,
        })
    }
}
