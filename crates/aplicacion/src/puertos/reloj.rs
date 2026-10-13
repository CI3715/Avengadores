use chrono::{DateTime, Utc};

/// Nazareth: Puerto del Reloj para desacoplar el tiempo del sistema y permitir pruebas reproducibles
pub trait Reloj: Send + Sync {
    fn ahora(&self) -> DateTime<Utc>;
}
