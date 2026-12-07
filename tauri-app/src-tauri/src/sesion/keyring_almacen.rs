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
    borrar_de_fallback()
}

// ---------------------------------------------------------------------------
// Almacenamiento seguro de Frase de Paso y Credenciales Git (Entrega 8: RF-INT-05, INV-16)
// Almacenamiento exclusivo en el llavero del SO sin fallbacks en texto plano
// ---------------------------------------------------------------------------

pub fn guardar_frase_paso_sync(frase: &str) -> Result<(), String> {
    let entry = Entry::new(SERVICE_NAME, KEY_FRASE_PASO)
        .map_err(|e| format!("Error accediendo al llavero seguro: {}", e))?;
    entry
        .set_password(frase)
        .map_err(|e| format!("Error guardando frase de paso en el llavero seguro: {}", e))?;
    Ok(())
}

pub fn recuperar_frase_paso_sync() -> Option<String> {
    let entry = Entry::new(SERVICE_NAME, KEY_FRASE_PASO).ok()?;
    let pwd = entry.get_password().ok()?;
    if !pwd.trim().is_empty() {
        Some(pwd)
    } else {
        None
    }
}

pub fn borrar_frase_paso_sync() -> Result<(), String> {
    if let Ok(entry) = Entry::new(SERVICE_NAME, KEY_FRASE_PASO) {
        let _ = entry.delete_password();
    }
    Ok(())
}

pub fn guardar_credenciales_git_sync(creds: &str) -> Result<(), String> {
    let entry = Entry::new(SERVICE_NAME, KEY_GIT_CREDS)
        .map_err(|e| format!("Error accediendo al llavero seguro: {}", e))?;
    entry.set_password(creds).map_err(|e| {
        format!(
            "Error guardando credenciales Git en el llavero seguro: {}",
            e
        )
    })?;
    Ok(())
}

pub fn recuperar_credenciales_git_sync() -> Option<String> {
    let entry = Entry::new(SERVICE_NAME, KEY_GIT_CREDS).ok()?;
    let pwd = entry.get_password().ok()?;
    if !pwd.trim().is_empty() {
        Some(pwd)
    } else {
        None
    }
}

pub fn borrar_credenciales_git_sync() -> Result<(), String> {
    if let Ok(entry) = Entry::new(SERVICE_NAME, KEY_GIT_CREDS) {
        let _ = entry.delete_password();
    }
    Ok(())
}

fn guardar_en_fallback(token: &str) -> Result<(), String> {
    let ruta = ruta_archivo_fallback()
        .ok_or("No se pudo determinar el directorio para el fallback de sesión")?;
    super::almacen_fallback::guardar(&ruta, token)
}

fn recuperar_de_fallback() -> Option<String> {
    let ruta = ruta_archivo_fallback()?;
    super::almacen_fallback::recuperar(&ruta)
}

fn borrar_de_fallback() -> Result<(), String> {
    match ruta_archivo_fallback() {
        Some(ruta) => super::almacen_fallback::borrar(&ruta),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    static BLOQUEO: std::sync::Mutex<()> = std::sync::Mutex::new(());
    use super::*;

    #[test]
    fn test_ciclo_token_seguro_guardar_recuperar_borrar() {
        let _guardia = BLOQUEO.lock().unwrap();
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
        let _guardia = BLOQUEO.lock().unwrap();
        let token = "token_de_prueba_fallback_directo";
        if ruta_archivo_fallback().is_some() {
            assert!(guardar_en_fallback(token).is_ok());
            assert_eq!(recuperar_de_fallback().as_deref(), Some(token));
            borrar_de_fallback().unwrap();
            assert_eq!(recuperar_de_fallback(), None);
        }
    }
}
