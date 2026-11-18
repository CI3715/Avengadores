pub mod generador_id;
pub mod reloj;
pub mod repositorio;

pub use generador_id::GeneradorId;
pub use reloj::Reloj;
pub use repositorio::RepositorioLibro;

pub mod sincronizacion;
pub use sincronizacion::RepositorioSincronizacion;
