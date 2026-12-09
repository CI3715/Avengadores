use aplicacion::puertos::{GeneradorId, Reloj};
use chrono::{DateTime, Local, NaiveDate, Utc};
use uuid::Uuid;

/// Adaptador concreto que provee la hora real del sistema operativo en formato UTC
/// y la fecha contable en el horario local del dispositivo.
#[derive(Debug, Default, Clone, Copy)]
pub struct RelojSistema;

impl Reloj for RelojSistema {
    fn ahora(&self) -> DateTime<Utc> {
        Utc::now()
    }

    fn fecha_contable(&self) -> NaiveDate {
        Local::now().date_naive()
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
