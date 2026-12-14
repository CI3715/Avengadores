use aplicacion::puertos::TransporteSincronizacion;
use git2::{
    Cred, ErrorCode, FetchOptions, IndexAddOption, PushOptions, RemoteCallbacks, Repository,
    Signature,
};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Adaptador de transporte para sincronización sobre repositorios Git usando `git2` en memoria (RF-INT-03, RF-INT-05).
/// Las credenciales se inyectan exclusivamente vía callback en memoria (`RemoteCallbacks::credentials`),
/// sin escribirlas en `.git/config` ni exponerlas en argumentos de procesos del sistema operativo.
#[derive(Debug, Clone)]
pub struct TransporteGit {
    pub ruta_repo: PathBuf,
    pub dispositivo_id: String,
    pub url_remota: Option<String>,
    pub rama: String,
    pub credenciales: Option<String>,
}

fn validar_segmento_seguro(valor: &str, etiqueta: &str) -> Result<(), String> {
    let v = valor.trim();
    if v.is_empty()
        || v.starts_with('-')
        || v.contains("..")
        || v.contains('/')
        || v.contains('\\')
        || !v
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(format!(
            "Identificador inválido para {}: '{}'",
            etiqueta, valor
        ));
    }
    Ok(())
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
        let disp_id = dispositivo_id.into();
        validar_segmento_seguro(&disp_id, "dispositivo_id")?;

        let branch = rama
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty())
            .unwrap_or_else(|| "main".to_string());
        validar_segmento_seguro(&branch, "rama")?;

        if let Some(ref url) = url_remota {
            let u = url.trim();
            if u.starts_with('-') || u.is_empty() {
                return Err("La URL remota Git no es válida.".to_string());
            }
        }

        let ruta = ruta_repo.as_ref().to_path_buf();
        fs::create_dir_all(&ruta)
            .map_err(|e| format!("Error al crear directorio para repositorio Git: {}", e))?;

        let repo = if ruta.join(".git").exists() {
            Repository::open(&ruta).map_err(|e| format!("Error al abrir repositorio Git: {}", e))?
        } else {
            let repo = Repository::init(&ruta)
                .map_err(|e| format!("Fallo al inicializar repo Git: {}", e))?;
            let _ = repo.set_head(&format!("refs/heads/{}", branch));
            if let Ok(mut cfg) = repo.config() {
                let _ = cfg.set_str("user.name", "Cuentas Claras Sync");
                let _ = cfg.set_str("user.email", "sync@cuentasclaras.local");
            }
            repo
        };

        if let Some(ref url) = url_remota {
            let url_limpia = url.trim();
            if repo.find_remote("origin").is_ok() {
                repo.remote_set_url("origin", url_limpia)
                    .map_err(|e| format!("Error al actualizar remoto origin: {}", e))?;
            } else {
                repo.remote("origin", url_limpia)
                    .map_err(|e| format!("Error al configurar remoto origin: {}", e))?;
            }
        }

        Ok(Self {
            ruta_repo: ruta,
            dispositivo_id: disp_id,
            url_remota,
            rama: branch,
            credenciales,
        })
    }

    fn crear_callbacks(&self) -> RemoteCallbacks<'_> {
        let mut callbacks = RemoteCallbacks::new();
        let creds_opt = self.credenciales.clone();
        callbacks.credentials(move |_url, username_from_url, _allowed_types| {
            let raw = creds_opt
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| git2::Error::from_str("No hay credenciales Git configuradas"))?;

            if let Some((user, pass)) = raw.split_once(':') {
                Cred::userpass_plaintext(user, pass)
            } else {
                let user = username_from_url.unwrap_or("x-access-token");
                Cred::userpass_plaintext(user, raw)
            }
        });
        callbacks
    }

    fn clasificar_error_git(err: &git2::Error) -> String {
        if err.code() == ErrorCode::Auth {
            return super::formatear_error_transporte("AuthFailed");
        }
        let msg = err.message().to_lowercase();
        if msg.contains("401")
            || msg.contains("403")
            || msg.contains("auth")
            || msg.contains("credential")
            || msg.contains("permission")
            || msg.contains("denied")
        {
            return super::formatear_error_transporte("AuthFailed");
        }
        super::formatear_error_transporte("Unreachable")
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

    fn fusionar_fetch_remoto(&self, repo: &Repository) -> Result<(), String> {
        let fetch_head = match repo.find_reference("FETCH_HEAD") {
            Ok(r) => r,
            Err(_) => return Ok(()),
        };
        let fetch_commit = match repo.reference_to_annotated_commit(&fetch_head) {
            Ok(c) => c,
            Err(_) => return Ok(()),
        };
        let (analysis, _) = repo
            .merge_analysis(&[&fetch_commit])
            .map_err(|e| format!("Error en análisis de fusión Git: {}", e))?;

        if analysis.is_up_to_date() {
            return Ok(());
        }

        if analysis.is_fast_forward() || analysis.is_unborn() {
            let refname = format!("refs/heads/{}", self.rama);
            if let Ok(mut reference) = repo.find_reference(&refname) {
                reference
                    .set_target(fetch_commit.id(), "Fast-Forward sync")
                    .map_err(|e| format!("Error aplicando fast-forward: {}", e))?;
            } else {
                repo.reference(&refname, fetch_commit.id(), true, "Init branch from remote")
                    .map_err(|e| format!("Error creando rama local: {}", e))?;
            }
            repo.set_head(&refname)
                .map_err(|e| format!("Error actualizando HEAD: {}", e))?;
            repo.checkout_head(Some(git2::build::CheckoutBuilder::default().force()))
                .map_err(|e| format!("Error en checkout HEAD: {}", e))?;
            return Ok(());
        }

        if analysis.is_normal() {
            let head_commit = repo
                .head()
                .and_then(|h| h.peel_to_commit())
                .map_err(|e| format!("Error leyendo HEAD: {}", e))?;
            let remote_commit = repo
                .find_commit(fetch_commit.id())
                .map_err(|e| format!("Error leyendo commit remoto: {}", e))?;
            let mut idx = repo
                .merge_commits(&head_commit, &remote_commit, None)
                .map_err(|e| format!("Error fusionando commits de sync: {}", e))?;
            if idx.has_conflicts() {
                return Err("Conflicto en repositorio Git durante sincronización.".to_string());
            }
            let tree_oid = idx
                .write_tree_to(repo)
                .map_err(|e| format!("Error escribiendo árbol fusionado: {}", e))?;
            let tree = repo
                .find_tree(tree_oid)
                .map_err(|e| format!("Error buscando árbol: {}", e))?;
            let sig = Signature::now("Cuentas Claras Sync", "sync@cuentasclaras.local")
                .map_err(|e| format!("Error creando firma Git: {}", e))?;
            repo.commit(
                Some("HEAD"),
                &sig,
                &sig,
                "sync: fusiona lotes remotos",
                &tree,
                &[&head_commit, &remote_commit],
            )
            .map_err(|e| format!("Error creando commit de fusión: {}", e))?;
            repo.checkout_head(Some(git2::build::CheckoutBuilder::default().force()))
                .map_err(|e| format!("Error actualizando working tree: {}", e))?;
        }

        Ok(())
    }

    /// Sincroniza con el repositorio remoto (`fetch` + fusión segura) usando `git2` en memoria.
    pub fn sincronizar_remoto_entrada(&self) -> Result<(), String> {
        if self.url_remota.is_none() {
            return Ok(());
        }

        let repo = Repository::open(&self.ruta_repo)
            .map_err(|e| format!("Error abriendo repositorio Git: {}", e))?;
        let mut remote = repo
            .find_remote("origin")
            .map_err(|_| super::formatear_error_transporte("Unreachable"))?;

        let mut fetch_opts = FetchOptions::new();
        fetch_opts.remote_callbacks(self.crear_callbacks());

        let refspec = format!("refs/heads/{0}:refs/remotes/origin/{0}", self.rama);
        if let Err(err) = remote.fetch(&[&refspec], Some(&mut fetch_opts), None) {
            if err.code() == ErrorCode::NotFound || err.message().contains("reference") {
                return Ok(());
            }
            return Err(Self::clasificar_error_git(&err));
        }

        self.fusionar_fetch_remoto(&repo)
    }
}

impl TransporteSincronizacion for TransporteGit {
    fn escribir_lote(&self, lote_id: &str, datos_cifrados: &[u8]) -> Result<(), String> {
        validar_segmento_seguro(lote_id, "lote_id")?;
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
        validar_segmento_seguro(dispositivo_id, "dispositivo_id")?;
        validar_segmento_seguro(lote_id, "lote_id")?;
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
        validar_segmento_seguro(dispositivo_id, "dispositivo_id")?;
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
        let repo = Repository::open(&self.ruta_repo)
            .map_err(|e| format!("Error al abrir repositorio Git: {}", e))?;

        let mut index = repo
            .index()
            .map_err(|e| format!("Error al abrir índice Git: {}", e))?;

        let patron = format!("{}/*", self.dispositivo_id);
        index
            .add_all([&patron], IndexAddOption::DEFAULT, None)
            .map_err(|e| format!("Error al indexar lotes del dispositivo: {}", e))?;
        index
            .write()
            .map_err(|e| format!("Error al escribir índice Git: {}", e))?;

        let tree_oid = index
            .write_tree()
            .map_err(|e| format!("Error al escribir árbol Git: {}", e))?;
        let tree = repo
            .find_tree(tree_oid)
            .map_err(|e| format!("Error al leer árbol Git: {}", e))?;

        let head_commit = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
        let head_tree = head_commit.as_ref().and_then(|c| c.tree().ok());
        let hay_cambios = match &head_commit {
            Some(c) => c.tree_id() != tree_oid,
            None => !tree.is_empty(),
        };

        if hay_cambios {
            let cant_archivos = repo
                .diff_tree_to_tree(head_tree.as_ref(), Some(&tree), None)
                .map(|diff| diff.deltas().len())
                .unwrap_or(1)
                .max(1);
            let mensaje = super::construir_mensaje_commit_sync(&self.dispositivo_id, cant_archivos);
            let sig = Signature::now("Cuentas Claras Sync", "sync@cuentasclaras.local")
                .map_err(|e| format!("Error al crear firma Git: {}", e))?;
            let parents: Vec<&git2::Commit> = head_commit.iter().collect();
            repo.commit(Some("HEAD"), &sig, &sig, &mensaje, &tree, &parents)
                .map_err(|e| format!("Fallo al confirmar cambios Git: {}", e))?;
        }

        if self.url_remota.is_some() {
            let mut remote = repo
                .find_remote("origin")
                .map_err(|_| super::formatear_error_transporte("Unreachable"))?;
            let refspec = format!("refs/heads/{0}:refs/heads/{0}", self.rama);

            for intento in 1..=3 {
                let mut push_opts = PushOptions::new();
                push_opts.remote_callbacks(self.crear_callbacks());
                match remote.push(&[&refspec], Some(&mut push_opts)) {
                    Ok(()) => return Ok(()),
                    Err(err) => {
                        let clasificado = Self::clasificar_error_git(&err);
                        if clasificado == super::formatear_error_transporte("AuthFailed") {
                            return Err(clasificado);
                        }
                        if intento == 3 {
                            return Err(clasificado);
                        }
                        let _ = self.sincronizar_remoto_entrada();
                    }
                }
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

        transporte
            .escribir_lote("lote_001", b"datos_git_1")
            .unwrap();
        transporte
            .escribir_lote("lote_002", b"datos_git_2")
            .unwrap();

        transporte.publicar_cambios().unwrap();

        let repo = Repository::open(&temp_dir).unwrap();
        let ultimo_commit = repo.head().unwrap().peel_to_commit().unwrap();
        assert_eq!(
            ultimo_commit.message().unwrap(),
            crate::adaptadores::construir_mensaje_commit_sync("dispositivo_git_1", 2)
        );

        let leido = transporte
            .leer_lote("dispositivo_git_1", "lote_001")
            .unwrap();
        assert_eq!(leido, b"datos_git_1");

        let lotes = transporte
            .listar_lotes_dispositivo("dispositivo_git_1")
            .unwrap();
        assert_eq!(lotes, vec!["lote_001", "lote_002"]);

        let disp = transporte.listar_dispositivos().unwrap();
        assert_eq!(disp, vec!["dispositivo_git_1"]);

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_git_transporte_rechaza_traversal_y_flags() {
        let temp_dir = std::env::temp_dir().join(format!("cc_test_git_{}", uuid::Uuid::new_v4()));
        assert!(TransporteGit::nuevo(&temp_dir, "../escape", None, None).is_err());
        assert!(
            TransporteGit::nuevo(&temp_dir, "disp_ok", None, Some("-u origin".into())).is_err()
        );
        let transporte = TransporteGit::nuevo(&temp_dir, "disp_ok", None, None).unwrap();
        assert!(transporte.escribir_lote("../mal", b"x").is_err());
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
