use aplicacion::puertos::TransporteSincronizacion;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Adaptador de transporte para carpetas compartidas (Dropbox, Syncthing, Google Drive)
/// con arquitectura libre de conflictos y escritura atómica (RF-INT-03, RF-INT-07).
#[derive(Debug, Clone)]
pub struct TransporteCarpetaCompartida {
    pub ruta_raiz: PathBuf,
    pub dispositivo_id: String,
}

impl TransporteCarpetaCompartida {
    pub fn nuevo<P: AsRef<Path>>(ruta_raiz: P, dispositivo_id: impl Into<String>) -> Self {
        let ruta = ruta_raiz.as_ref().to_path_buf();
        let _ = fs::create_dir_all(&ruta);
        Self {
            ruta_raiz: ruta,
            dispositivo_id: dispositivo_id.into(),
        }
    }

    fn validar_segmento(valor: &str, campo: &str) -> Result<String, String> {
        let trimmed = valor.trim();
        if trimmed.is_empty()
            || trimmed == "."
            || trimmed == ".."
            || trimmed.contains("..")
            || trimmed.contains('/')
            || trimmed.contains('\\')
            || trimmed.contains('\0')
        {
            return Err(format!(
                "Identificador inválido en '{}': contiene caracteres o secuencias de ruta no permitidas",
                campo
            ));
        }
        Ok(trimmed.to_string())
    }

    fn normalizar_nombre_lote(lote_id: &str) -> Result<(String, String), String> {
        let limpio = Self::validar_segmento(lote_id, "lote_id")?;
        if let Some(base) = limpio.strip_suffix(".bin") {
            Ok((format!("{}.tmp", base), limpio))
        } else {
            Ok((format!("{}.tmp", limpio), format!("{}.bin", limpio)))
        }
    }

    fn nombre_base_lote(archivo: &str) -> String {
        if let Some(base) = archivo.strip_suffix(".bin") {
            base.to_string()
        } else {
            archivo.to_string()
        }
    }
}

impl TransporteSincronizacion for TransporteCarpetaCompartida {
    fn destino_id(&self) -> String {
        format!("carpeta:{}", self.ruta_raiz.to_string_lossy())
    }

    fn escribir_lote(&self, lote_id: &str, datos_cifrados: &[u8]) -> Result<(), String> {
        let dispositivo = Self::validar_segmento(&self.dispositivo_id, "dispositivo_id")?;
        let dir_dispositivo = self.ruta_raiz.join(&dispositivo);
        fs::create_dir_all(&dir_dispositivo)
            .map_err(|e| format!("Error al crear directorio de dispositivo: {}", e))?;

        let (nombre_tmp, nombre_final) = Self::normalizar_nombre_lote(lote_id)?;
        let archivo_tmp = dir_dispositivo.join(&nombre_tmp);
        let archivo_final = dir_dispositivo.join(&nombre_final);

        let mut file = File::create(&archivo_tmp).map_err(|e| {
            format!(
                "Error al crear archivo temporal {}: {}",
                archivo_tmp.display(),
                e
            )
        })?;
        file.write_all(datos_cifrados)
            .map_err(|e| format!("Error al escribir datos cifrados: {}", e))?;
        file.sync_all()
            .map_err(|e| format!("Error al sincronizar a disco (fsync): {}", e))?;

        fs::rename(&archivo_tmp, &archivo_final)
            .map_err(|e| format!("Error en renombrado atómico de lote: {}", e))?;

        Ok(())
    }

    fn leer_lote(&self, dispositivo_id: &str, lote_id: &str) -> Result<Vec<u8>, String> {
        let dispositivo = Self::validar_segmento(dispositivo_id, "dispositivo_id")?;
        let dir_dispositivo = self.ruta_raiz.join(&dispositivo);
        if !dir_dispositivo.exists() || !dir_dispositivo.is_dir() {
            return Err(format!(
                "Dispositivo '{}' no encontrado en el destino",
                dispositivo_id
            ));
        }

        let (_, nombre_final) = Self::normalizar_nombre_lote(lote_id)?;
        let archivo_final = dir_dispositivo.join(&nombre_final);

        if !archivo_final.exists() {
            return Err(format!(
                "Lote '{}' no encontrado para el dispositivo '{}'",
                lote_id, dispositivo_id
            ));
        }

        fs::read(&archivo_final)
            .map_err(|e| format!("Error al leer lote {}: {}", archivo_final.display(), e))
    }

    fn listar_lotes_dispositivo(&self, dispositivo_id: &str) -> Result<Vec<String>, String> {
        let dispositivo = Self::validar_segmento(dispositivo_id, "dispositivo_id")?;
        let dir_dispositivo = self.ruta_raiz.join(&dispositivo);
        if !dir_dispositivo.exists() || !dir_dispositivo.is_dir() {
            return Ok(Vec::new());
        }

        let mut lotes = Vec::new();
        let entries = fs::read_dir(&dir_dispositivo).map_err(|e| {
            format!(
                "Error al listar directorio {}: {}",
                dir_dispositivo.display(),
                e
            )
        })?;

        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension() {
                    if ext == "bin" {
                        if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                            lotes.push(Self::nombre_base_lote(file_name));
                        }
                    }
                }
            }
        }

        lotes.sort();
        Ok(lotes)
    }

    fn listar_dispositivos(&self) -> Result<Vec<String>, String> {
        if !self.ruta_raiz.exists() {
            return Ok(Vec::new());
        }

        let mut dispositivos = Vec::new();
        let entries = fs::read_dir(&self.ruta_raiz).map_err(|e| {
            format!(
                "Error al listar raíz de transporte {}: {}",
                self.ruta_raiz.display(),
                e
            )
        })?;

        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.is_dir() {
                if let Some(nombre) = path.file_name().and_then(|n| n.to_str()) {
                    // Ignora carpetas ocultas o de metadatos tipo .git o .tmp
                    if !nombre.starts_with('.') {
                        dispositivos.push(nombre.to_string());
                    }
                }
            }
        }

        dispositivos.sort();
        Ok(dispositivos)
    }

    fn publicar_cambios(&self) -> Result<(), String> {
        // En carpeta compartida, la persistencia en disco es inmediata y atómica vía fsync.
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_carpeta_contrato_escritura_lectura_y_listado() {
        let temp_dir =
            std::env::temp_dir().join(format!("cc_test_carpeta_{}", uuid::Uuid::new_v4()));
        let transporte = TransporteCarpetaCompartida::nuevo(&temp_dir, "laptop_ana");

        // 1. Escritura de lotes
        transporte
            .escribir_lote("lote_002", b"datos_lote_2")
            .unwrap();
        transporte
            .escribir_lote("lote_001", b"datos_lote_1")
            .unwrap();
        transporte.publicar_cambios().unwrap();

        // 2. Lectura
        let datos1 = transporte.leer_lote("laptop_ana", "lote_001").unwrap();
        assert_eq!(datos1, b"datos_lote_1");

        // 3. Listado de lotes ordenados
        let lotes = transporte.listar_lotes_dispositivo("laptop_ana").unwrap();
        assert_eq!(lotes, vec!["lote_001", "lote_002"]);

        // 4. Listado de dispositivos
        let dispositivos = transporte.listar_dispositivos().unwrap();
        assert_eq!(dispositivos, vec!["laptop_ana"]);

        // Limpieza
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_carpeta_escritura_atomica_y_resistencia_a_fallos() {
        let temp_dir =
            std::env::temp_dir().join(format!("cc_test_atomica_{}", uuid::Uuid::new_v4()));
        let transporte = TransporteCarpetaCompartida::nuevo(&temp_dir, "dispositivo_a");

        // Escribir lote válido
        transporte
            .escribir_lote("lote_valido", b"contenido_valido")
            .unwrap();

        // Simular archivo temporal residual a medio escribir (interrupción)
        let dir_disp = temp_dir.join("dispositivo_a");
        let archivo_tmp_incompleto = dir_disp.join("lote_interrumpido.tmp");
        fs::write(&archivo_tmp_incompleto, b"medio_escribir").unwrap();

        // Verificar que el listado de lotes NO incluye el .tmp
        let lotes = transporte
            .listar_lotes_dispositivo("dispositivo_a")
            .unwrap();
        assert_eq!(lotes, vec!["lote_valido"]);

        // El lote válido se lee sin corrupción
        let leido = transporte
            .leer_lote("dispositivo_a", "lote_valido")
            .unwrap();
        assert_eq!(leido, b"contenido_valido");

        // Limpieza
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
