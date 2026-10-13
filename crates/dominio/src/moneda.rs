use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CodigoMoneda {
    VES,
    USD,
    EUR,
    USDT,
}

impl CodigoMoneda {
    pub fn as_str(&self) -> &'static str {
        match self {
            CodigoMoneda::VES => "VES",
            CodigoMoneda::USD => "USD",
            CodigoMoneda::EUR => "EUR",
            CodigoMoneda::USDT => "USDT",
        }
    }

    pub fn decimales(&self) -> u8 {
        2
    }

    pub fn simbolo(&self) -> &'static str {
        match self {
            CodigoMoneda::VES => "Bs.",
            CodigoMoneda::USD => "$",
            CodigoMoneda::EUR => "€",
            CodigoMoneda::USDT => "USDT",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moneda {
    pub codigo: CodigoMoneda,
    pub nombre: String,
    pub simbolo: String,
    pub decimales: u8,
}

/// Alejandro: Define aquí el catálogo base de monedas (VES, USD, EUR, USDT) [RF-CAM-01]
pub fn catalogo_base() -> Vec<Moneda> {
    vec![
        Moneda {
            codigo: CodigoMoneda::VES,
            nombre: "Bolívar".to_string(),
            simbolo: "Bs.".to_string(),
            decimales: 2,
        },
        Moneda {
            codigo: CodigoMoneda::USD,
            nombre: "Dólar estadounidense".to_string(),
            simbolo: "$".to_string(),
            decimales: 2,
        },
        Moneda {
            codigo: CodigoMoneda::EUR,
            nombre: "Euro".to_string(),
            simbolo: "€".to_string(),
            decimales: 2,
        },
        Moneda {
            codigo: CodigoMoneda::USDT,
            nombre: "Tether (dólar digital)".to_string(),
            simbolo: "USDT".to_string(),
            decimales: 2,
        },
    ]
}
