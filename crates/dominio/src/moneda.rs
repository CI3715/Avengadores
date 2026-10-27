use serde::{Deserialize, Serialize};

use crate::errores::ErrorDominio;

/// Alejandro: Catálogo de monedas de fábrica inmutables (RF-CAM-01, INV-01, INV-02)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CodigoMoneda {
    VES,
    USD,
    EUR,
    USDT,
}

impl CodigoMoneda {
    pub const CODIGOS_BASE: [&'static str; 4] = ["VES", "USD", "EUR", "USDT"];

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

    pub fn de_str(codigo: &str) -> Option<Self> {
        match codigo.trim() {
            "VES" => Some(CodigoMoneda::VES),
            "USD" => Some(CodigoMoneda::USD),
            "EUR" => Some(CodigoMoneda::EUR),
            "USDT" => Some(CodigoMoneda::USDT),
            _ => None,
        }
    }
}

/// Alejandro: Entidad Moneda de fábrica (inmutable)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moneda {
    pub codigo: CodigoMoneda,
    pub nombre: String,
    pub simbolo: String,
    pub decimales: u8,
}

/// Alejandro: Entidad Moneda Propia / Personalizada (RF-CAM-01)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonedaPropia {
    pub codigo: String,
    pub nombre: String,
    pub simbolo: String,
    pub decimales: u8,
}

/// Alejandro: Define el catálogo base de monedas de fábrica (VES, USD, EUR, USDT) [RF-CAM-01]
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

/// Alejandro: Verifica si un código corresponde a una de las cuatro monedas fijas de fábrica (RF-CAM-01)
pub fn es_moneda_base(codigo: &str) -> bool {
    let cod = codigo.trim();
    CodigoMoneda::CODIGOS_BASE
        .iter()
        .any(|b| b.eq_ignore_ascii_case(cod))
}

/// Alejandro: Valida el código de una moneda propia (3 a 5 letras mayúsculas estrictas: ^[A-Z]{3,5}$)
pub fn validar_codigo_moneda(codigo: &str) -> Result<(), ErrorDominio> {
    let cod = codigo.trim();
    if cod.len() < 3 || cod.len() > 5 || !cod.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(ErrorDominio::MonedaInvalida {
            campo: "codigo",
            mensaje: "El código de la moneda debe contener entre 3 y 5 letras mayúsculas (A-Z)."
                .to_string(),
        });
    }
    Ok(())
}

/// Alejandro: Valida y construye una moneda propia según las reglas de RF-CAM-01 y Decisión 4.A
pub fn validar_moneda_propia(
    codigo: &str,
    nombre: &str,
    simbolo: &str,
    decimales: u8,
) -> Result<MonedaPropia, ErrorDominio> {
    validar_codigo_moneda(codigo)?;

    let nom_trim = nombre.trim();
    if nom_trim.is_empty() {
        return Err(ErrorDominio::MonedaInvalida {
            campo: "nombre",
            mensaje: "Escribe el nombre de la moneda.".to_string(),
        });
    }

    let sim_trim = simbolo.trim();
    if sim_trim.is_empty() {
        return Err(ErrorDominio::MonedaInvalida {
            campo: "simbolo",
            mensaje: "Escribe el símbolo de la moneda.".to_string(),
        });
    }

    if decimales > 8 {
        return Err(ErrorDominio::MonedaInvalida {
            campo: "decimales",
            mensaje: "El número de decimales debe estar entre 0 y 8.".to_string(),
        });
    }

    Ok(MonedaPropia {
        codigo: codigo.trim().to_string(),
        nombre: nom_trim.to_string(),
        simbolo: sim_trim.to_string(),
        decimales,
    })
}

/// Alejandro: Valida que las monedas fijas de fábrica no puedan modificarse ni eliminarse (RF-CAM-01)
pub fn validar_inmutabilidad_moneda_base(codigo: &str) -> Result<(), ErrorDominio> {
    if es_moneda_base(codigo) {
        return Err(ErrorDominio::MonedaInvalida {
            campo: "codigo",
            mensaje: "Las cuatro monedas de fábrica (VES, USD, EUR y USDT) son fijas y no se pueden modificar ni eliminar.".to_string(),
        });
    }
    Ok(())
}
