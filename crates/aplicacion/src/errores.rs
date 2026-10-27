use dominio::ErrorDominio;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErrorAplicacion {
    #[error("{mensaje}")]
    Validacion {
        campo: &'static str,
        mensaje: String,
    },

    #[error("Error de dominio: {0}")]
    Dominio(#[from] ErrorDominio),

    #[error("Error de repositorio o sistema: {0}")]
    Repositorio(String),
}

impl ErrorAplicacion {
    pub fn campo(&self) -> &'static str {
        match self {
            ErrorAplicacion::Dominio(e) => e.campo(),
            ErrorAplicacion::Validacion { campo, .. } => campo,
            ErrorAplicacion::Repositorio(_) => "sistema",
        }
    }
}

impl ErrorAplicacion {
    /// Mensaje apto para la interfaz; los detalles técnicos permanecen en el error interno.
    pub fn a_dto(&self) -> crate::dtos::ErrorValidacionDto {
        let mensaje = match self {
            Self::Dominio(e) => e.to_string(),
            Self::Validacion { mensaje, .. } => mensaje.clone(),
            Self::Repositorio(_) => {
                "No se pudo completar la operación local. Intente nuevamente.".into()
            }
        };
        crate::dtos::ErrorValidacionDto {
            campo: self.campo().into(),
            mensaje,
        }
    }
}
pub(crate) fn validacion(campo: &'static str, mensaje: impl Into<String>) -> ErrorAplicacion {
    ErrorAplicacion::Validacion {
        campo,
        mensaje: mensaje.into(),
    }
}
