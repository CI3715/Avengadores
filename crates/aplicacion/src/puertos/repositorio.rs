use dominio::EventoLibro;

use crate::errores::ErrorAplicacion;

/// Nazareth: Puerto del Repositorio del Libro
/// Define las operaciones que la aplicación necesita para persistir y consultar eventos.
pub trait RepositorioLibro: Send + Sync {
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion>;
    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion>;
    /// Comparar trim().to_lowercase() para ambos nombres. No requiere red.
    fn existe_cuenta_con_nombre(&self, nombre: &str) -> Result<bool, ErrorAplicacion>;
}
