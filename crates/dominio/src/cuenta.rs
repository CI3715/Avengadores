use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

use crate::errores::ErrorDominio;
use crate::evento::EventoLibro;
use crate::moneda::CodigoMoneda;
use crate::movimiento::TipoMovimiento;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TipoCuenta {
    Efectivo,
    Banco,
    BilleteraDigital,
}

impl TipoCuenta {
    pub fn as_str(&self) -> &'static str {
        match self {
            TipoCuenta::Efectivo => "efectivo",
            TipoCuenta::Banco => "banco",
            TipoCuenta::BilleteraDigital => "billetera_digital",
        }
    }
}

/// Composición detallada del saldo contable de una cuenta (Sección 2.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComposicionSaldo {
    pub saldo_inicial: Decimal,
    pub total_ingresos: Decimal,
    pub total_gastos: Decimal,
    pub total_ajustes: Decimal,
    pub saldo_actual: Decimal,
}

/// Alejandro: Entidad Cuenta (RF-LIB-01, INV-18)
/// La moneda nunca puede cambiar tras crearse la cuenta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cuenta {
    pub id: Uuid,
    pub nombre: String,
    pub tipo: TipoCuenta,
    pub moneda: CodigoMoneda,
    pub saldo_inicial: Decimal,
    pub saldo_actual: Decimal,
}

impl Cuenta {
    /// Alejandro: Implementa la validación de nombre no vacío, saldo no negativo y escala decimal
    pub fn nueva(
        id: Uuid,
        nombre: String,
        tipo: TipoCuenta,
        moneda: CodigoMoneda,
        saldo_inicial: Decimal,
    ) -> Result<Self, ErrorDominio> {
        let nombre_trim = nombre.trim();
        if nombre_trim.is_empty() {
            return Err(ErrorDominio::NombreVacio { campo: "nombre" });
        }
        if saldo_inicial < Decimal::ZERO {
            return Err(ErrorDominio::SaldoInvalido {
                campo: "saldo_inicial",
                mensaje: "El saldo inicial no puede ser negativo.".to_string(),
            });
        }
        let max_decimales = u32::from(moneda.decimales());
        if saldo_inicial.scale() > max_decimales {
            return Err(ErrorDominio::SaldoInvalido {
                campo: "saldo_inicial",
                mensaje: format!(
                    "El saldo inicial no puede tener más de {} decimales para {}.",
                    max_decimales,
                    moneda.as_str()
                ),
            });
        }
        Ok(Self {
            id,
            nombre: nombre_trim.to_string(),
            tipo,
            moneda,
            saldo_inicial,
            saldo_actual: saldo_inicial,
        })
    }

    /// Getter para la moneda (la moneda no puede cambiarse luego, INV-18).
    pub fn moneda(&self) -> CodigoMoneda {
        self.moneda
    }

    /// Calcula el saldo actual exacto proyectando todos los movimientos y ajustes (INV-05).
    pub fn calcular_saldo(&self, eventos: &[EventoLibro]) -> Result<Decimal, ErrorDominio> {
        calcular_saldo_cuenta(self.id, self.saldo_inicial, self.moneda, eventos)
    }

    /// Calcula la composición detallada del saldo (saldo inicial, ingresos, gastos, ajustes).
    pub fn calcular_composicion(
        &self,
        eventos: &[EventoLibro],
    ) -> Result<ComposicionSaldo, ErrorDominio> {
        calcular_composicion_cuenta(self.id, self.saldo_inicial, self.moneda, eventos)
    }
}

/// Función pura de proyección de saldo (INV-05):
/// Saldo actual = saldo inicial + ingresos - gastos + ajustes
pub fn calcular_saldo_cuenta(
    cuenta_id: Uuid,
    saldo_inicial: Decimal,
    moneda: CodigoMoneda,
    eventos: &[EventoLibro],
) -> Result<Decimal, ErrorDominio> {
    let composicion = calcular_composicion_cuenta(cuenta_id, saldo_inicial, moneda, eventos)?;
    Ok(composicion.saldo_actual)
}

/// Proyecta la composición matemática exacta del saldo respetando idempotencia (INV-13 e INV-05).
pub fn calcular_composicion_cuenta(
    cuenta_id: Uuid,
    saldo_inicial: Decimal,
    moneda: CodigoMoneda,
    eventos: &[EventoLibro],
) -> Result<ComposicionSaldo, ErrorDominio> {
    let mut total_ingresos = Decimal::ZERO;
    let mut total_gastos = Decimal::ZERO;
    let mut total_ajustes = Decimal::ZERO;
    let mut eventos_procesados = HashSet::new();

    for evento in eventos {
        if !eventos_procesados.insert(evento.id()) {
            continue; // Idempotencia (INV-13): eventos duplicados se procesan una sola vez
        }

        match evento {
            EventoLibro::MovimientoRegistrado(m) if m.cuenta_id == cuenta_id => {
                if m.monto.moneda != moneda {
                    return Err(ErrorDominio::MonedasDistintas {
                        de: m.monto.moneda.as_str().to_string(),
                        a: moneda.as_str().to_string(),
                    });
                }
                match m.tipo {
                    TipoMovimiento::Ingreso => total_ingresos += m.monto.cantidad,
                    TipoMovimiento::Gasto => total_gastos += m.monto.cantidad,
                }
            }
            EventoLibro::GastoDeGrupoAplicado(gasto) if gasto.cuenta_id == cuenta_id => {
                if gasto.monto.moneda != moneda {
                    return Err(ErrorDominio::MonedasDistintas {
                        de: gasto.monto.moneda.as_str().to_string(),
                        a: moneda.as_str().to_string(),
                    });
                }
                total_gastos += gasto.monto.cantidad;
            }
            EventoLibro::MovimientoCorregido(c) if c.cuenta_id == cuenta_id => {
                if c.monto_ajuste.moneda != moneda {
                    return Err(ErrorDominio::MonedasDistintas {
                        de: c.monto_ajuste.moneda.as_str().to_string(),
                        a: moneda.as_str().to_string(),
                    });
                }
                total_ajustes += c.monto_ajuste.cantidad;
            }
            _ => {}
        }
    }

    let saldo_actual = saldo_inicial + total_ingresos - total_gastos + total_ajustes;

    Ok(ComposicionSaldo {
        saldo_inicial,
        total_ingresos,
        total_gastos,
        total_ajustes,
        saldo_actual,
    })
}
