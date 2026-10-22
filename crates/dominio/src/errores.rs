use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ErrorDominio {
    #[error("El campo '{campo}' no puede estar vacío ni contener solo espacios")]
    NombreVacio { campo: &'static str },

    #[error("El nombre '{nombre}' ya existe para otra cuenta")]
    NombreDuplicado {
        campo: &'static str,
        nombre: String,
    },

    #[error("La moneda '{moneda}' no pertenece al catálogo válido")]
    MonedaDesconocida {
        campo: &'static str,
        moneda: String,
    },

    #[error("El saldo inicial en el campo '{campo}' es inválido: {mensaje}")]
    SaldoInvalido {
        campo: &'static str,
        mensaje: String,
    },

    #[error("No se pueden sumar o comparar montos de monedas distintas ({de} vs {a})")]
    MonedasDistintas { de: String, a: String },

    #[error("La moneda de una cuenta no puede cambiarse después de creada")]
    MonedaInmutable,

    #[error("El monto en el campo '{campo}' es inválido: {mensaje}")]
    MontoInvalido {
        campo: &'static str,
        mensaje: String,
    },

    #[error("La categoría en el campo '{campo}' es inválida: {mensaje}")]
    CategoriaInvalida {
        campo: &'static str,
        mensaje: String,
    },

    #[error("La fecha en el campo '{campo}' es inválida: {mensaje}")]
    FechaInvalida {
        campo: &'static str,
        mensaje: String,
    },

    #[error("Un movimiento registrado es inmutable: no se puede modificar ni eliminar (INV-04)")]
    MovimientoInmutable,

    #[error("Las categorías base son de fábrica y no pueden eliminarse ni modificarse")]
    CategoriaBaseInmutable,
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
            ErrorDominio::CategoriaBaseInmutable => "categoria",
        }
    }
}
