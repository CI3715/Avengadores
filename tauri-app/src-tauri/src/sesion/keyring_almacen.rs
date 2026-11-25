use keyring::Entry;
use std::fs;
use std::path::PathBuf;

const SERVICE_NAME: &str = "cuentas_claras_desktop";

// Las pruebas usan otra entrada del llavero y otro archivo de respaldo,
// así correr `cargo test` nunca borra la sesión real de quien usa la app.
#[cfg(not(test))]
const USER_KEY: &str = "token_sesion_activo";
#[cfg(test)]
const USER_KEY: &str = "token_sesion_pruebas";

#[cfg(not(test))]
const KEY_FRASE_PASO: &str = "sync_frase_paso";
#[cfg(test)]
const KEY_FRASE_PASO: &str = "sync_frase_paso_pruebas";

#[cfg(not(test))]
const KEY_GIT_CREDS: &str = "sync_git_credenciales";
#[cfg(test)]
const KEY_GIT_CREDS: &str = "sync_git_credenciales_pruebas";

#[cfg(not(test))]
const ARCHIVO_FALLBACK: &str = ".token_sesion_fallback";
#[cfg(test)]
const ARCHIVO_FALLBACK: &str = ".token_sesion_fallback_pruebas";

#[cfg(not(test))]
const ARCHIVO_FALLBACK_FRASE: &str = ".sync_frase_fallback";
#[cfg(test)]
const ARCHIVO_FALLBACK_FRASE: &str = ".sync_frase_fallback_pruebas";

#[cfg(not(test))]
const ARCHIVO_FALLBACK_GIT: &str = ".sync_git_fallback";
#[cfg(test)]
const ARCHIVO_FALLBACK_GIT: &str = ".sync_git_fallback_pruebas";

/// Resuelve la ruta del archivo de fallback local cuando el entorno (ej. contenedor, headless o WSL sin dbus)
/// no dispone de servicio de llavero del SO.
fn ruta_archivo_fallback() -> Option<PathBuf> {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let dir = PathBuf::from(appdata).join("com.nando.tauri-app");
        let _ = fs::create_dir_all(&dir);
        return Some(dir.join(ARCHIVO_FALLBACK));
    }
    if let Ok(home) = std::env::var("HOME") {
        let dir = PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("com.nando.tauri-app");
        let _ = fs::create_dir_all(&dir);
        return Some(dir.join(ARCHIVO_FALLBACK));
    }
    None
}

/// Guarda el token JWT en el almacén de secretos del sistema operativo (Credential Manager en Windows,
/// Secret Service en Linux, Keychain en macOS) mediante el crate keyring (RES-07).
/// Si la plataforma no dispone de servicio de llavero activo, recurre al fallback local de resiliencia.
pub fn guardar_token_seguro(token: &str) -> Result<(), String> {
    match Entry::new(SERVICE_NAME, USER_KEY) {
        Ok(entry) => match entry.set_password(token) {
            Ok(()) => Ok(()),
            Err(e) => {
                eprintln!(
                    "[Keyring] No se pudo guardar en el llavero del SO ({:?}). Usando fallback de resiliencia.",
                    e
                );
                guardar_en_fallback(token)
            }
        },
        Err(e) => {
            eprintln!(
                "[Keyring] Error accediendo al almacén de secretos: {:?}. Usando fallback de resiliencia.",
                e
            );
            guardar_en_fallback(token)
        }
    }
}

/// Recupera el token de sesión activo desde el almacén de secretos del sistema operativo.
/// Si no está disponible en el llavero, intenta recuperarlo del fallback local.
pub fn recuperar_token_seguro() -> Option<String> {
    if let Ok(entry) = Entry::new(SERVICE_NAME, USER_KEY) {
        if let Ok(token) = entry.get_password() {
            if !token.trim().is_empty() {
                return Some(token);
            }
        }
    }

    recuperar_de_fallback()
}

/// Borra el token de sesión del almacén de secretos del sistema operativo y del archivo de fallback.
pub fn borrar_token_seguro() -> Result<(), String> {
    if let Ok(entry) = Entry::new(SERVICE_NAME, USER_KEY) {
        let _ = entry.delete_password();
    }
    borrar_de_fallback();
    Ok(())
}

// ---------------------------------------------------------------------------
// Almacenamiento seguro de Frase de Paso y Credenciales Git (Entrega 8: RF-INT-05, INV-16)
// ---------------------------------------------------------------------------

fn ruta_fallback_especifica(nombre_archivo: &str) -> Option<PathBuf> {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let dir = PathBuf::from(appdata).join("com.nando.tauri-app");
        let _ = fs::create_dir_all(&dir);
        return Some(dir.join(nombre_archivo));
    }
    if let Ok(home) = std::env::var("HOME") {
        let dir = PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("com.nando.tauri-app");
        let _ = fs::create_dir_all(&dir);
        return Some(dir.join(nombre_archivo));
    }
    None
}

pub fn guardar_frase_paso_sync(frase: &str) -> Result<(), String> {
    match Entry::new(SERVICE_NAME, KEY_FRASE_PASO) {
        Ok(entry) => match entry.set_password(frase) {
            Ok(()) => Ok(()),
            Err(_) => {
                if let Some(ruta) = ruta_fallback_especifica(ARCHIVO_FALLBACK_FRASE) {
                    fs::write(ruta, frase).map_err(|e| e.to_string())
                } else {
                    Err("No se pudo guardar la frase de paso".into())
                }
            }
        },
        Err(_) => {
            if let Some(ruta) = ruta_fallback_especifica(ARCHIVO_FALLBACK_FRASE) {
                fs::write(ruta, frase).map_err(|e| e.to_string())
            } else {
                Err("No se pudo acceder al llavero".into())
            }
        }
    }
}

pub fn recuperar_frase_paso_sync() -> Option<String> {
    if let Ok(entry) = Entry::new(SERVICE_NAME, KEY_FRASE_PASO) {
        if let Ok(pwd) = entry.get_password() {
            if !pwd.trim().is_empty() {
                return Some(pwd);
            }
        }
    }
    let ruta = ruta_fallback_especifica(ARCHIVO_FALLBACK_FRASE)?;
    let contenido = fs::read_to_string(ruta).ok()?;
    let trim = contenido.trim().to_string();
    if trim.is_empty() {
        None
    } else {
        Some(trim)
    }
}

pub fn borrar_frase_paso_sync() -> Result<(), String> {
    if let Ok(entry) = Entry::new(SERVICE_NAME, KEY_FRASE_PASO) {
        let _ = entry.delete_password();
    }
    if let Some(ruta) = ruta_fallback_especifica(ARCHIVO_FALLBACK_FRASE) {
        let _ = fs::remove_file(ruta);
    }
    Ok(())
}

pub fn guardar_credenciales_git_sync(creds: &str) -> Result<(), String> {
    match Entry::new(SERVICE_NAME, KEY_GIT_CREDS) {
        Ok(entry) => match entry.set_password(creds) {
            Ok(()) => Ok(()),
            Err(_) => {
                if let Some(ruta) = ruta_fallback_especifica(ARCHIVO_FALLBACK_GIT) {
                    fs::write(ruta, creds).map_err(|e| e.to_string())
                } else {
                    Err("No se pudo guardar credenciales Git".into())
                }
            }
        },
        Err(_) => {
            if let Some(ruta) = ruta_fallback_especifica(ARCHIVO_FALLBACK_GIT) {
                fs::write(ruta, creds).map_err(|e| e.to_string())
            } else {
                Err("No se pudo acceder al llavero".into())
            }
        }
    }
}

pub fn recuperar_credenciales_git_sync() -> Option<String> {
    if let Ok(entry) = Entry::new(SERVICE_NAME, KEY_GIT_CREDS) {
        if let Ok(pwd) = entry.get_password() {
            if !pwd.trim().is_empty() {
                return Some(pwd);
            }
        }
    }
    let ruta = ruta_fallback_especifica(ARCHIVO_FALLBACK_GIT)?;
    let contenido = fs::read_to_string(ruta).ok()?;
    let trim = contenido.trim().to_string();
    if trim.is_empty() {
        None
    } else {
        Some(trim)
    }
}

pub fn borrar_credenciales_git_sync() -> Result<(), String> {
    if let Ok(entry) = Entry::new(SERVICE_NAME, KEY_GIT_CREDS) {
        let _ = entry.delete_password();
    }
    if let Some(ruta) = ruta_fallback_especifica(ARCHIVO_FALLBACK_GIT) {
        let _ = fs::remove_file(ruta);
    }
    Ok(())
}


fn guardar_en_fallback(token: &str) -> Result<(), String> {
    if let Some(ruta) = ruta_archivo_fallback() {
        fs::write(&ruta, token).map_err(|e| format!("Error guardando token en fallback: {}", e))
    } else {
        Err("No se pudo determinar el directorio para el fallback de sesión".into())
    }
}

fn recuperar_de_fallback() -> Option<String> {
    let ruta = ruta_archivo_fallback()?;
    let contenido = fs::read_to_string(ruta).ok()?;
    let trim = contenido.trim().to_string();
    if trim.is_empty() {
        None
    } else {
        Some(trim)
    }
}

fn borrar_de_fallback() {
    if let Some(ruta) = ruta_archivo_fallback() {
        let _ = fs::remove_file(ruta);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ciclo_token_seguro_guardar_recuperar_borrar() {
        let token_prueba = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.prueba_token";

        let resultado = guardar_token_seguro(token_prueba);
        assert!(
            resultado.is_ok(),
            "Debe guardar el token exitosamente (vía keyring o fallback de resiliencia)"
        );

        let token_recuperado = recuperar_token_seguro();
        assert_eq!(
            token_recuperado.as_deref(),
            Some(token_prueba),
            "El token recuperado debe coincidir exactamente"
        );

        let borrado = borrar_token_seguro();
        assert!(borrado.is_ok(), "Debe borrar el token exitosamente");

        let tras_borrado = recuperar_token_seguro();
        assert_eq!(
            tras_borrado, None,
            "Tras borrar el token no debe existir ninguna sesión activa"
        );
    }

    #[test]
    fn test_fallback_directo() {
        let token = "token_de_prueba_fallback_directo";
        if ruta_archivo_fallback().is_some() {
            assert!(guardar_en_fallback(token).is_ok());
            assert_eq!(recuperar_de_fallback().as_deref(), Some(token));
            borrar_de_fallback();
            assert_eq!(recuperar_de_fallback(), None);
        }
    }
}
