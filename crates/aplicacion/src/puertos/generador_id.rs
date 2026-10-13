use uuid::Uuid;

/// Nazareth: Puerto para la generación de identificadores únicos
pub trait GeneradorId: Send + Sync {
    fn nuevo_id(&self) -> Uuid;
}
