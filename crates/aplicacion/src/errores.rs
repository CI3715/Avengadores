use dominio::ErrorDominio;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErrorAplicacion {
    #[error("Error de dominio: {0}")]
    Dominio(#[from] ErrorDominio),

    #[error("Error de repositorio o sistema: {0}")]
    Repositorio(String),
}

impl ErrorAplicacion {
    pub fn campo(&self) -> &'static str {
        match self {
            ErrorAplicacion::Dominio(e) => e.campo(),
            ErrorAplicacion::Repositorio(_) => "sistema",
        }
    }
}
