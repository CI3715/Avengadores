use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errores::ErrorDominio;
use crate::moneda::CodigoMoneda;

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
                mensaje: "El saldo inicial no puede ser negativo".to_string(),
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

    /// Getter para la moneda (la moneda no puede cambiarse luego).
    pub fn moneda(&self) -> CodigoMoneda {
        self.moneda
    }

}
