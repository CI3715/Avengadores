use dominio::EventoLibro;

use crate::{dtos::ResumenImportacionDto, errores::ErrorAplicacion, puertos::RepositorioLibro};

pub trait RepositorioImportacion: RepositorioLibro {
    /// Aplica eventos candidatos en una sola operación atómica transaccional.
    fn aplicar_importacion_transaccional(
        &mut self,
        eventos_candidatos: &[EventoLibro],
    ) -> Result<ResumenImportacionDto, ErrorAplicacion>;
}
