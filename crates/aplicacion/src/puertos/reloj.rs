use chrono::{DateTime, NaiveDate, Utc};

/// Nazareth: Puerto del Reloj para desacoplar el tiempo del sistema y permitir pruebas reproducibles
pub trait Reloj: Send + Sync {
    /// Instante real en UTC para sellar `timestamp` de eventos y sincronización.
    fn ahora(&self) -> DateTime<Utc>;

    /// Fecha contable vigente ("hoy") según el calendario local del dispositivo.
    fn fecha_contable(&self) -> NaiveDate {
        self.ahora().date_naive()
    }
}
