/// Puerto abstracto para transportes de sincronización física (RNF-14, RNF-15).
/// Permite intercambiar el mecanismo de almacenamiento (Carpeta Compartida, Git remoto, En Memoria)
/// sin modificar el núcleo de dominio ni los casos de uso.
pub trait TransporteSincronizacion: Send + Sync {
    /// Identificador canónico del destino para particionar lotes y eventos procesados.
    fn destino_id(&self) -> String {
        "default".to_string()
    }

    /// Prepara o descarga cambios remotos antes de listar dispositivos y lotes (ej. git pull/fetch).
    fn sincronizar_entrada(&self) -> Result<(), String> {
        Ok(())
    }

    /// Escribe un lote cifrado en el medio de transporte bajo el identificador de lote especificado.
    /// Cada dispositivo escribe exclusivamente en su propio espacio dentro del destino.
    fn escribir_lote(&self, lote_id: &str, datos_cifrados: &[u8]) -> Result<(), String>;

    /// Lee un lote específico perteneciente a un dispositivo determinado.
    fn leer_lote(&self, dispositivo_id: &str, lote_id: &str) -> Result<Vec<u8>, String>;

    /// Lista los identificadores de todos los lotes disponibles para un dispositivo dado.
    fn listar_lotes_dispositivo(&self, dispositivo_id: &str) -> Result<Vec<String>, String>;

    /// Lista todos los identificadores de dispositivos que tienen lotes en el destino.
    fn listar_dispositivos(&self) -> Result<Vec<String>, String>;

    /// Confirma o publica los cambios hacia el destino final (ej. commit y push en Git).
    fn publicar_cambios(&self) -> Result<(), String>;
}
