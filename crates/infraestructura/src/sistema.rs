use aplicacion::puertos::{GeneradorId, Reloj};
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Adaptador concreto que provee la hora real del sistema operativo en formato UTC.
/// Utilizado en produccion para estampar los eventos inmutables del libro.
#[derive(Debug, Default, Clone, Copy)]
pub struct RelojSistema;

impl Reloj for RelojSistema {
    fn ahora(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

/// Adaptador concreto para la creacion de identificadores unicos universales (UUID v4).
#[derive(Debug, Default, Clone, Copy)]
pub struct GeneradorIdUuid;

impl GeneradorId for GeneradorIdUuid {
    fn nuevo_id(&self) -> Uuid {
        Uuid::new_v4()
    }
}
