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
    /// Alejandro: Implementa la validación de decimales de la moneda fija (INV-03)
    pub fn nuevo(cantidad: Decimal, moneda: CodigoMoneda) -> Result<Self, ErrorDominio> {
        let max_decimales = u32::from(moneda.decimales());
        if cantidad.scale() > max_decimales {
            return Err(ErrorDominio::SaldoInvalido {
                campo: "saldo_inicial",
                mensaje: format!(
                    "El monto no puede tener más de {} decimales para {}.",
                    max_decimales,
                    moneda.as_str()
                ),
            });
        }
        Ok(Self { cantidad, moneda })
    }

    /// Alejandro: Valida la escala decimal para cualquier moneda (fábrica o propia de 0 a 8 decimales) (INV-01, INV-03)
    pub fn validar_escala(
        cantidad: Decimal,
        max_decimales: u8,
        codigo_moneda: &str,
    ) -> Result<(), ErrorDominio> {
        if cantidad.scale() > u32::from(max_decimales) {
            return Err(ErrorDominio::MontoInvalido {
                campo: "monto",
                mensaje: format!(
                    "El monto no puede tener más de {} decimales para la moneda {}.",
                    max_decimales, codigo_moneda
                ),
            });
        }
        Ok(())
    }

    /// Alejandro: Implementa la Regla de Oro (INV-02): Prohibido sumar monedas distintas sin tasa explícita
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
