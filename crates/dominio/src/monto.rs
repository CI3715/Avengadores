use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::errores::ErrorDominio;
use crate::moneda::CodigoMoneda;

/// Alejandro: Value Object Monto (INV-01, INV-03)
/// Representa el par indivisible cantidad + moneda con aritmética exacta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Monto {
    pub cantidad: Decimal,
    pub moneda: CodigoMoneda,
}

impl Monto {
    /// Alejandro: Implementa la validación de decimales de la moneda (INV-03)
    pub fn nuevo(cantidad: Decimal, moneda: CodigoMoneda) -> Result<Self, ErrorDominio> {
        // Implementar validación de escala decimal según moneda.decimales()
        let max_decimales = u32::from(moneda.decimales());
        if cantidad.scale() > max_decimales {
            return Err(ErrorDominio::SaldoInvalido {
                campo: "saldo_inicial",
                mensaje: format!(
                    "La cantidad {} excede los {} decimales de {}",
                    cantidad, max_decimales, moneda.as_str()
                ),
            });
        }
        Ok(Self { cantidad, moneda })
    }

    /// Alejandro: Implementa la suma asegurando que no se sumen monedas distintas sin tasa (INV-02)
    pub fn sumar(&self, otro: &Monto) -> Result<Monto, ErrorDominio> {
        if self.moneda != otro.moneda {
            return Err(ErrorDominio::MonedasDistintas {
                de: self.moneda.as_str().to_string(),
                a: otro.moneda.as_str().to_string(),
            });
        }
        Ok(Monto {
            cantidad: self.cantidad + otro.cantidad,
            moneda: self.moneda,
        })
    }
}
