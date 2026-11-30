use aplicacion::puertos::TransporteSincronizacion;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Adaptador de transporte para sincronización sobre repositorios Git (RF-INT-03, RF-INT-05).
/// Cada dispositivo escribe exclusivamente en su carpeta designada, garantizando cero conflictos de fusión.
#[derive(Debug, Clone)]
pub struct TransporteGit {
    pub ruta_repo: PathBuf,
    pub dispositivo_id: String,
    pub url_remota: Option<String>,
    pub rama: String,
    pub credenciales: Option<String>,
}

impl TransporteGit {
    pub fn nuevo<P: AsRef<Path>>(
        ruta_repo: P,
        dispositivo_id: impl Into<String>,
        url_remota: Option<String>,
        rama: Option<String>,
    ) -> Result<Self, String> {
        Self::nuevo_con_credenciales(ruta_repo, dispositivo_id, url_remota, rama, None)
    }

    pub fn nuevo_con_credenciales<P: AsRef<Path>>(
        ruta_repo: P,
        dispositivo_id: impl Into<String>,
        url_remota: Option<String>,
        rama: Option<String>,
        credenciales: Option<String>,
    ) -> Result<Self, String> {
        let ruta = ruta_repo.as_ref().to_path_buf();
        fs::create_dir_all(&ruta)
            .map_err(|e| format!("Error al crear directorio para repositorio Git: {}", e))?;

        let disp_id = dispositivo_id.into();
        let branch = rama.unwrap_or_else(|| "main".to_string());

        let git_dir = ruta.join(".git");
        if !git_dir.exists() {
            // Inicializar repositorio local si no existe
            let salida = Command::new("git")
                .arg("init")
                .arg(&ruta)
                .env("GIT_TERMINAL_PROMPT", "0")
                .output()
                .map_err(|e| format!("Error al ejecutar git init: {}", e))?;

            if !salida.status.success() {
                return Err(format!(
                    "Fallo al inicializar repo Git: {}",
                    String::from_utf8_lossy(&salida.stderr)
                ));
            }

            // Configurar rama inicial
            let _ = Command::new("git")
                .current_dir(&ruta)
                .args(["branch", "-M", &branch])
                .env("GIT_TERMINAL_PROMPT", "0")
                .output();

            // Configurar usuario por defecto si no existe para evitar bloqueos
            let _ = Command::new("git")
                .current_dir(&ruta)
                .args(["config", "user.name", "Cuentas Claras Sync"])
                .env("GIT_TERMINAL_PROMPT", "0")
                .output();
            let _ = Command::new("git")
                .current_dir(&ruta)
                .args(["config", "user.email", "sync@cuentasclaras.local"])
                .env("GIT_TERMINAL_PROMPT", "0")
                .output();
        }

        // Si se provee URL remota, asegurar remote origin
        if let Some(ref url) = url_remota {
            let _ = Command::new("git")
                .current_dir(&ruta)
                .args(["remote", "remove", "origin"])
                .env("GIT_TERMINAL_PROMPT", "0")
                .output();

            let _ = Command::new("git")
                .current_dir(&ruta)
                .args(["remote", "add", "origin", url])
                .env("GIT_TERMINAL_PROMPT", "0")
                .output();
        }

        Ok(Self {
            ruta_repo: ruta,
            dispositivo_id: disp_id,
            url_remota,
            rama: branch,
            credenciales,
        })
    }

    /// Construye una URL autenticada efímera si el remoto es HTTPS y hay credenciales en memoria,
    /// sin guardarla jamás en el archivo de configuración en disco (INV-16).
    fn url_efimera_autenticada(&self) -> Option<String> {
        let url = self.url_remota.as_ref()?;
        let creds = self.credenciales.as_ref()?.trim();
        if creds.is_empty() {
            return Some(url.clone());
        }
        if url.starts_with("https://") {
            let rest = &url["https://".len()..];
            Some(format!("https://{}@{}", creds, rest))
        } else {
            Some(url.clone())
        }
    }

    fn normalizar_nombre_lote(lote_id: &str) -> (String, String) {
        if lote_id.ends_with(".bin") {
            let base = lote_id.trim_end_matches(".bin").to_string();
            (format!("{}.tmp", base), lote_id.to_string())
        } else {
            (format!("{}.tmp", lote_id), format!("{}.bin", lote_id))
        }
    }

    fn nombre_base_lote(archivo: &str) -> String {
        if archivo.ends_with(".bin") {
            archivo.trim_end_matches(".bin").to_string()
        } else {
            archivo.to_string()
        }
    }

    /// Sincroniza con el repositorio remoto (fetch + pull) antes de leer
    pub fn sincronizar_remoto_entrada(&self) -> Result<(), String> {
        if self.url_remota.is_none() {
            return Ok(());
        }

        let remote_target = self
            .url_efimera_autenticada()
            .unwrap_or_else(|| "origin".to_string());

        let salida = Command::new("git")
            .current_dir(&self.ruta_repo)
            .args(["pull", "--rebase", &remote_target, &self.rama])
            .env("GIT_TERMINAL_PROMPT", "0")
            .output();

        match salida {
            Ok(s) => {
                if !s.status.success() {
                    let err = String::from_utf8_lossy(&s.stderr);
                    if err.contains("Authentication failed")
                        || err.contains("Permission denied")
                        || err.contains("terminal prompts disabled")
                    {
                        return Err(super::formatear_error_transporte("AuthFailed"));
                    }
                    // Si el remoto está vacío aún o es nuevo, no es error fatal
                    if !err.contains("couldn't find remote ref") && !err.contains("no such ref") {
                        return Err(super::formatear_error_transporte("Unreachable"));
                    }
                }
                Ok(())
            }
            Err(_) => Err(super::formatear_error_transporte("Unreachable")),
        }
    }
}

impl TransporteSincronizacion for TransporteGit {
    fn escribir_lote(&self, lote_id: &str, datos_cifrados: &[u8]) -> Result<(), String> {
        let dir_dispositivo = self.ruta_repo.join(&self.dispositivo_id);
        fs::create_dir_all(&dir_dispositivo)
            .map_err(|e| format!("Error al crear directorio Git de dispositivo: {}", e))?;

        let (nombre_tmp, nombre_final) = Self::normalizar_nombre_lote(lote_id);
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
            .map_err(|e| format!("Error al escribir lote: {}", e))?;
        file.sync_all()
            .map_err(|e| format!("Error en fsync: {}", e))?;

        fs::rename(&archivo_tmp, &archivo_final)
            .map_err(|e| format!("Error en renombrado atómico: {}", e))?;

        Ok(())
    }

    fn leer_lote(&self, dispositivo_id: &str, lote_id: &str) -> Result<Vec<u8>, String> {
        let dir_dispositivo = self.ruta_repo.join(dispositivo_id);
        if !dir_dispositivo.exists() || !dir_dispositivo.is_dir() {
            return Err(format!(
                "Dispositivo '{}' no encontrado en el destino",
                dispositivo_id
            ));
        }

        let (_, nombre_final) = Self::normalizar_nombre_lote(lote_id);
        let archivo_final = dir_dispositivo.join(&nombre_final);

        if !archivo_final.exists() {
            return Err(format!(
                "Lote '{}' no encontrado para el dispositivo '{}'",
                lote_id, dispositivo_id
            ));
        }

        fs::read(&archivo_final)
            .map_err(|e| format!("Error al leer lote Git {}: {}", archivo_final.display(), e))
    }

    fn listar_lotes_dispositivo(&self, dispositivo_id: &str) -> Result<Vec<String>, String> {
        let dir_dispositivo = self.ruta_repo.join(dispositivo_id);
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
        if !self.ruta_repo.exists() {
            return Ok(Vec::new());
        }

        let mut dispositivos = Vec::new();
        let entries = fs::read_dir(&self.ruta_repo).map_err(|e| {
            format!(
                "Error al listar directorio Git {}: {}",
                self.ruta_repo.display(),
                e
            )
        })?;

        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.is_dir() {
                if let Some(nombre) = path.file_name().and_then(|n| n.to_str()) {
                    if !nombre.starts_with('.') {
                        dispositivos.push(nombre.to_string());
                    }
                }
            }
        }

        dispositivos.sort();
        Ok(dispositivos)
    }

    fn destino_id(&self) -> String {
        if let Some(ref url) = self.url_remota {
            format!("git:{}:{}", url, self.rama)
        } else {
            format!("git:{}:{}", self.ruta_repo.to_string_lossy(), self.rama)
        }
    }

    fn sincronizar_entrada(&self) -> Result<(), String> {
        self.sincronizar_remoto_entrada()
    }

    fn publicar_cambios(&self) -> Result<(), String> {
        // 1. Git add acotado a los archivos de sincronización del dispositivo
        let dir_dispositivo = self.ruta_repo.join(&self.dispositivo_id);
        if dir_dispositivo.exists() {
            let _ = Command::new("git")
                .current_dir(&self.ruta_repo)
                .args(["add", &self.dispositivo_id])
                .env("GIT_TERMINAL_PROMPT", "0")
                .output()
                .map_err(|e| format!("Error al ejecutar git add: {}", e))?;
        }

        // 2. Verificar si hay cambios en el índice por commitear
        let status_out = Command::new("git")
            .current_dir(&self.ruta_repo)
            .args(["diff", "--cached", "--name-only"])
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .map_err(|e| format!("Error al consultar git status: {}", e))?;

        let staged_str = String::from_utf8_lossy(&status_out.stdout);
        if !staged_str.trim().is_empty() {
            // 3. Crear commit con mensaje semántico ADR-17
            let mensaje = super::construir_mensaje_commit_sync(&self.dispositivo_id, 1);
            let commit_res = Command::new("git")
                .current_dir(&self.ruta_repo)
                .args(["commit", "-m", &mensaje])
                .env("GIT_TERMINAL_PROMPT", "0")
                .output()
                .map_err(|e| format!("Error al ejecutar git commit: {}", e))?;

            if !commit_res.status.success() {
                return Err(format!(
                    "Fallo al confirmar cambios Git: {}",
                    String::from_utf8_lossy(&commit_res.stderr)
                ));
            }
        }

        // 4. Si hay URL remota, push con reintentos (cubre commits recién hechos o pendientes)
        if self.url_remota.is_some() {
            let remote_target = self
                .url_efimera_autenticada()
                .unwrap_or_else(|| "origin".to_string());
            let max_reintentos = 3;
            let mut exito = false;

            for intento in 1..=max_reintentos {
                let push_res = Command::new("git")
                    .current_dir(&self.ruta_repo)
                    .args(["push", "-u", &remote_target, &self.rama])
                    .env("GIT_TERMINAL_PROMPT", "0")
                    .output();

                match push_res {
                    Ok(out) if out.status.success() => {
                        exito = true;
                        break;
                    }
                    Ok(out) => {
                        let err_msg = String::from_utf8_lossy(&out.stderr);
                        if err_msg.contains("Authentication failed")
                            || err_msg.contains("Permission denied")
                            || err_msg.contains("terminal prompts disabled")
                        {
                            return Err(super::formatear_error_transporte("AuthFailed"));
                        }

                        // Reintento: pull rebase y volver a intentar push
                        let _ = Command::new("git")
                            .current_dir(&self.ruta_repo)
                            .args(["pull", "--rebase", &remote_target, &self.rama])
                            .env("GIT_TERMINAL_PROMPT", "0")
                            .output();
                    }
                    Err(_) => {
                        if intento == max_reintentos {
                            return Err(super::formatear_error_transporte("Unreachable"));
                        }
                    }
                }
            }

            if !exito {
                return Err(super::formatear_error_transporte("Unreachable"));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_git_transporte_escritura_lectura_y_commit() {
        let temp_dir = std::env::temp_dir().join(format!("cc_test_git_{}", uuid::Uuid::new_v4()));
        let transporte = TransporteGit::nuevo(&temp_dir, "dispositivo_git_1", None, None).unwrap();

        // 1. Escribir lotes
        transporte
            .escribir_lote("lote_001", b"datos_git_1")
            .unwrap();
        transporte
            .escribir_lote("lote_002", b"datos_git_2")
            .unwrap();

        // 2. Publicar cambios (git commit)
        transporte.publicar_cambios().unwrap();

        // 3. Leer lote
        let leido = transporte
            .leer_lote("dispositivo_git_1", "lote_001")
            .unwrap();
        assert_eq!(leido, b"datos_git_1");

        // 4. Listar lotes ordenados
        let lotes = transporte
            .listar_lotes_dispositivo("dispositivo_git_1")
            .unwrap();
        assert_eq!(lotes, vec!["lote_001", "lote_002"]);

        // 5. Listar dispositivos
        let disp = transporte.listar_dispositivos().unwrap();
        assert_eq!(disp, vec!["dispositivo_git_1"]);

        // Limpieza
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
