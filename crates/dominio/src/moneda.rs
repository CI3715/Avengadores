use std::collections::HashMap;
use std::sync::RwLock;

use serde::{Deserialize, Serialize};

use crate::errores::ErrorDominio;

static REGISTRO_PERSONALIZADAS: RwLock<Option<HashMap<String, (&'static str, u8)>>> =
    RwLock::new(None);

/// Registra o actualiza el símbolo y decimales de una moneda personalizada en el catálogo de memoria (RF-CAM-01).
pub fn registrar_moneda_personalizada(codigo: &str, simbolo: &str, decimales: u8) {
    if let Ok(mut guard) = REGISTRO_PERSONALIZADAS.write() {
        let map = guard.get_or_insert_with(HashMap::new);
        let simbolo_static: &'static str = Box::leak(simbolo.to_string().into_boxed_str());
        map.insert(codigo.trim().to_uppercase(), (simbolo_static, decimales));
    }
}

/// Consulta si una moneda personalizada está registrada en memoria.
pub fn buscar_moneda_personalizada(codigo: &str) -> Option<(&'static str, u8)> {
    let guard = REGISTRO_PERSONALIZADAS.read().ok()?;
    let map = guard.as_ref()?;
    map.get(&codigo.trim().to_uppercase()).copied()
}

/// Limpia las monedas personalizadas registradas (útil para pruebas unitarias).
pub fn limpiar_monedas_personalizadas() {
    if let Ok(mut guard) = REGISTRO_PERSONALIZADAS.write() {
        *guard = None;
    }
}

/// Alejandro: Catálogo de monedas de fábrica inmutables (RF-CAM-01, INV-01, INV-02)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodigoMoneda {
    VES,
    USD,
    EUR,
    USDT,
    Personalizada([u8; 5], u8),
}

impl CodigoMoneda {
    pub const CODIGOS_BASE: [&'static str; 4] = ["VES", "USD", "EUR", "USDT"];

    pub fn as_str(&self) -> &str {
        match self {
            CodigoMoneda::VES => "VES",
            CodigoMoneda::USD => "USD",
            CodigoMoneda::EUR => "EUR",
            CodigoMoneda::USDT => "USDT",
            CodigoMoneda::Personalizada(buf, len) => {
                std::str::from_utf8(&buf[..*len as usize]).unwrap_or("")
            }
        }
    }

    pub fn decimales(&self) -> u8 {
        match self {
            CodigoMoneda::VES | CodigoMoneda::USD | CodigoMoneda::EUR | CodigoMoneda::USDT => 2,
            CodigoMoneda::Personalizada(_, _) => {
                if let Some((_, dec)) = buscar_moneda_personalizada(self.as_str()) {
                    dec
                } else {
                    8
                }
            }
        }
    }

    pub fn simbolo(&self) -> &str {
        match self {
            CodigoMoneda::VES => "Bs.",
            CodigoMoneda::USD => "$",
            CodigoMoneda::EUR => "€",
            CodigoMoneda::USDT => "USDT",
            CodigoMoneda::Personalizada(_, _) => {
                if let Some((sim, _)) = buscar_moneda_personalizada(self.as_str()) {
                    sim
                } else {
                    self.as_str()
                }
            }
        }
    }

    pub fn de_str(codigo: &str) -> Option<Self> {
        let cod = codigo.trim();
        match cod {
            "VES" => Some(CodigoMoneda::VES),
            "USD" => Some(CodigoMoneda::USD),
            "EUR" => Some(CodigoMoneda::EUR),
            "USDT" => Some(CodigoMoneda::USDT),
            other => {
                if (3..=5).contains(&other.len()) && other.chars().all(|c| c.is_ascii_uppercase()) {
                    let mut buf = [0u8; 5];
                    let bytes = other.as_bytes();
                    buf[..bytes.len()].copy_from_slice(bytes);
                    Some(CodigoMoneda::Personalizada(buf, bytes.len() as u8))
                } else {
                    None
                }
            }
        }
    }
}

impl std::fmt::Display for CodigoMoneda {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl Serialize for CodigoMoneda {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CodigoMoneda {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        CodigoMoneda::de_str(&s)
            .ok_or_else(|| serde::de::Error::custom(format!("Código de moneda inválido: {}", s)))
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

    registrar_moneda_personalizada(codigo, sim_trim, decimales);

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
