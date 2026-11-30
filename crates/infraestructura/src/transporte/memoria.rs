use aplicacion::puertos::TransporteSincronizacion;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub type MedioCompartido = Arc<Mutex<HashMap<String, HashMap<String, Vec<u8>>>>>;

/// Adaptador en memoria para pruebas de contrato de sincronización física (RNF-14, RNF-15).
/// Simula un medio compartido (ej. filesystem o repositorio Git remoto) donde múltiples
/// instancias de dispositivos escriben y leen lotes cifrados sin colisión.
#[derive(Clone)]
pub struct TransporteEnMemoria {
    pub dispositivo_id: String,
    pub medio: MedioCompartido,
}

impl TransporteEnMemoria {
    /// Crea una nueva instancia de transporte en memoria con un medio aislado.
    pub fn nuevo(dispositivo_id: impl Into<String>) -> Self {
        Self {
            dispositivo_id: dispositivo_id.into(),
            medio: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Crea una instancia vinculada a un medio compartido preexistente para simulación multi-dispositivo.
    pub fn con_medio(dispositivo_id: impl Into<String>, medio: MedioCompartido) -> Self {
        Self {
            dispositivo_id: dispositivo_id.into(),
            medio,
        }
    }

    /// Retorna una referencia clonada al medio compartido.
    pub fn medio(&self) -> MedioCompartido {
        Arc::clone(&self.medio)
    }
}

impl TransporteSincronizacion for TransporteEnMemoria {
    fn escribir_lote(&self, lote_id: &str, datos_cifrados: &[u8]) -> Result<(), String> {
        let mut guard = self.medio.lock().map_err(|e| e.to_string())?;
        let lotes_dispositivo = guard
            .entry(self.dispositivo_id.clone())
            .or_insert_with(HashMap::new);

        lotes_dispositivo.insert(lote_id.to_string(), datos_cifrados.to_vec());
        Ok(())
    }

    fn leer_lote(&self, dispositivo_id: &str, lote_id: &str) -> Result<Vec<u8>, String> {
        let guard = self.medio.lock().map_err(|e| e.to_string())?;
        let lotes_dispositivo = guard.get(dispositivo_id).ok_or_else(|| {
            format!(
                "Dispositivo '{}' no encontrado en el destino",
                dispositivo_id
            )
        })?;

        let contenido = lotes_dispositivo.get(lote_id).ok_or_else(|| {
            format!(
                "Lote '{}' no encontrado para el dispositivo '{}'",
                lote_id, dispositivo_id
            )
        })?;

        Ok(contenido.clone())
    }

    fn listar_lotes_dispositivo(&self, dispositivo_id: &str) -> Result<Vec<String>, String> {
        let guard = self.medio.lock().map_err(|e| e.to_string())?;
        if let Some(lotes) = guard.get(dispositivo_id) {
            let mut claves: Vec<String> = lotes.keys().cloned().collect();
            claves.sort();
            Ok(claves)
        } else {
            Ok(Vec::new())
        }
    }

    fn listar_dispositivos(&self) -> Result<Vec<String>, String> {
        let guard = self.medio.lock().map_err(|e| e.to_string())?;
        let mut dispositivos: Vec<String> = guard.keys().cloned().collect();
        dispositivos.sort();
        Ok(dispositivos)
    }

    fn publicar_cambios(&self) -> Result<(), String> {
        // En memoria los cambios son inmediatamente visibles en el medio compartido.
        Ok(())
    }
}
