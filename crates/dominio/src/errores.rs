use chrono::NaiveDate;
use thiserror::Error;

/// Alejandro: Errores del núcleo de dominio puro estructurados por campo (RNF-18).
/// Cumple con usabilidad: indican qué ocurrió y qué acción puede tomar el usuario,
/// sin exponer nombres internos de variables, columnas o trazas técnicas.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ErrorDominio {
    #[error("Los gastos de grupo no se pueden corregir desde el libro personal.")]
    MovimientoDeGrupoNoEditable,
    #[error("Escribe un nombre para la cuenta.")]
    NombreVacio { campo: &'static str },

    #[error("Ya existe una cuenta con el nombre '{nombre}'. Elige un nombre distinto.")]
    NombreDuplicado {
        campo: &'static str,
        nombre: String,
    },

    #[error("Selecciona una moneda válida del catálogo disponible.")]
    MonedaDesconocida {
        campo: &'static str,
        moneda: String,
    },

    #[error("{mensaje}")]
    SaldoInvalido {
        campo: &'static str,
        mensaje: String,
    },

    #[error("No se pueden operar montos de monedas distintas ({de} y {a}). Deben pertenecer a la misma moneda.")]
    MonedasDistintas { de: String, a: String },

    #[error("La moneda de la cuenta no se puede modificar una vez creada.")]
    MonedaInmutable,

    #[error("{mensaje}")]
    MontoInvalido {
        campo: &'static str,
        mensaje: String,
    },

    #[error("{mensaje}")]
    CategoriaInvalida {
        campo: &'static str,
        mensaje: String,
    },

    #[error("{mensaje}")]
    FechaInvalida {
        campo: &'static str,
        mensaje: String,
    },

    #[error("Un movimiento registrado no se puede modificar ni eliminar. Registra una corrección para asentar el ajuste.")]
    MovimientoInmutable,

    #[error("Las categorías predeterminadas de fábrica no pueden modificarse ni eliminarse.")]
    CategoriaBaseInmutable,

    /// Alejandro: Error de validación al registrar tasas de cambio (RF-CAM-03)
    #[error("{mensaje}")]
    TasaInvalida {
        campo: &'static str,
        mensaje: String,
    },

    /// Alejandro: Error de validación al crear monedas propias (RF-CAM-01)
    #[error("{mensaje}")]
    MonedaInvalida {
        campo: &'static str,
        mensaje: String,
    },

    /// Alejandro: Invariante INV-02 y RF-CAM-04: Aviso explícito de tasa faltante sin conversiones inventadas
    #[error("Falta una tasa de {origen} a {destino} con fecha igual o anterior al {fecha}")]
    TasaFaltante {
        origen: String,
        destino: String,
        fecha: NaiveDate,
    },
}

impl ErrorDominio {
    pub fn campo(&self) -> &'static str {
        match self {
            ErrorDominio::NombreVacio { campo } => campo,
            ErrorDominio::NombreDuplicado { campo, .. } => campo,
            ErrorDominio::MonedaDesconocida { campo, .. } => campo,
            ErrorDominio::SaldoInvalido { campo, .. } => campo,
            ErrorDominio::MontoInvalido { campo, .. } => campo,
            ErrorDominio::CategoriaInvalida { campo, .. } => campo,
            ErrorDominio::FechaInvalida { campo, .. } => campo,
            ErrorDominio::MonedasDistintas { .. } => "moneda",
            ErrorDominio::MonedaInmutable => "moneda",
            ErrorDominio::MovimientoInmutable => "movimiento",
            ErrorDominio::MovimientoDeGrupoNoEditable => "movimiento",
            ErrorDominio::CategoriaBaseInmutable => "categoria",
            ErrorDominio::TasaInvalida { campo, .. } => campo,
            ErrorDominio::MonedaInvalida { campo, .. } => campo,
            ErrorDominio::TasaFaltante { .. } => "tasa",
        }
    }
}

/// Alias para consultas de tasas según la especificación técnica de la Entrega 4
pub type TasaFaltanteError = ErrorDominio;
