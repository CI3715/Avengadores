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
const ARCHIVO_FRASE_PASO: &str = ".sync_frase_paso_fallback";
#[cfg(test)]
const ARCHIVO_FRASE_PASO: &str = ".sync_frase_paso_fallback_pruebas";

#[cfg(not(test))]
const ARCHIVO_GIT_CREDS: &str = ".sync_git_creds_fallback";
#[cfg(test)]
const ARCHIVO_GIT_CREDS: &str = ".sync_git_creds_fallback_pruebas";

fn resolver_directorio_datos() -> Option<PathBuf> {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let appdata_trim = appdata.trim();
        if !appdata_trim.is_empty() {
            return Some(PathBuf::from(appdata_trim).join("com.nando.tauri-app"));
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        let xdg_trim = xdg.trim();
        if !xdg_trim.is_empty() {
            return Some(PathBuf::from(xdg_trim).join("com.nando.tauri-app"));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let home_trim = home.trim();
        if !home_trim.is_empty() {
            return Some(
                PathBuf::from(home_trim)
                    .join(".local")
                    .join("share")
                    .join("com.nando.tauri-app"),
            );
        }
    }
    None
}

/// Resuelve la ruta del archivo de fallback cifrado local cuando el entorno (ej. contenedor, headless o WSL sin dbus)
/// no dispone de servicio de llavero del SO.
fn ruta_archivo_secreto(nombre_archivo: &str) -> Option<PathBuf> {
    let dir = resolver_directorio_datos()?;
    let _ = fs::create_dir_all(&dir);
    Some(dir.join(nombre_archivo))
}

#[cfg(test)]
fn ruta_archivo_fallback() -> Option<PathBuf> {
    ruta_archivo_secreto(ARCHIVO_FALLBACK)
}

fn guardar_en_archivo(nombre_archivo: &str, valor: &str) -> Result<(), String> {
    let ruta = ruta_archivo_secreto(nombre_archivo)
        .ok_or("No se pudo determinar el directorio para el respaldo cifrado local")?;
    super::almacen_fallback::guardar(&ruta, valor)
}

fn recuperar_de_archivo(nombre_archivo: &str) -> Option<String> {
    let ruta = ruta_archivo_secreto(nombre_archivo)?;
    super::almacen_fallback::recuperar(&ruta).filter(|v| !v.trim().is_empty())
}

fn borrar_de_archivo(nombre_archivo: &str) -> Result<(), String> {
    match ruta_archivo_secreto(nombre_archivo) {
        Some(ruta) => super::almacen_fallback::borrar(&ruta),
        None => Ok(()),
    }
}

fn guardar_secreto_seguro(
    key: &str,
    archivo_fallback: &str,
    valor: &str,
    etiqueta: &str,
) -> Result<(), String> {
    match Entry::new(SERVICE_NAME, key) {
        Ok(entry) => match entry.set_password(valor) {
            Ok(()) => {
                // Limpiar respaldo previo si el llavero del SO aceptó el secreto
                let _ = borrar_de_archivo(archivo_fallback);
                Ok(())
            }
            Err(e) => {
                eprintln!(
                    "[Keyring] No se pudo guardar {} en el llavero del SO ({:?}). Usando respaldo cifrado local.",
                    etiqueta, e
                );
                guardar_en_archivo(archivo_fallback, valor)
            }
        },
        Err(e) => {
            eprintln!(
                "[Keyring] Error accediendo al almacén para {}: {:?}. Usando respaldo cifrado local.",
                etiqueta, e
            );
            guardar_en_archivo(archivo_fallback, valor)
        }
    }
}

fn recuperar_secreto_seguro(key: &str, archivo_fallback: &str) -> Option<String> {
    if let Ok(entry) = Entry::new(SERVICE_NAME, key) {
        if let Ok(valor) = entry.get_password() {
            if !valor.trim().is_empty() {
                return Some(valor);
            }
        }
    }
    recuperar_de_archivo(archivo_fallback)
}

fn borrar_secreto_seguro(key: &str, archivo_fallback: &str) -> Result<(), String> {
    if let Ok(entry) = Entry::new(SERVICE_NAME, key) {
        let _ = entry.delete_password();
    }
    borrar_de_archivo(archivo_fallback)
}

/// Guarda el token JWT en el almacén de secretos del sistema operativo (Credential Manager en Windows,
/// Secret Service en Linux, Keychain en macOS) mediante el crate keyring (RES-07).
/// Si la plataforma no dispone de servicio de llavero activo, recurre al fallback cifrado local.
pub fn guardar_token_seguro(token: &str) -> Result<(), String> {
    guardar_secreto_seguro(USER_KEY, ARCHIVO_FALLBACK, token, "token de sesión")
}

/// Recupera el token de sesión activo desde el almacén de secretos del sistema operativo.
/// Si no está disponible en el llavero, intenta recuperarlo del fallback cifrado local.
pub fn recuperar_token_seguro() -> Option<String> {
    recuperar_secreto_seguro(USER_KEY, ARCHIVO_FALLBACK)
}

/// Borra el token de sesión del almacén de secretos del sistema operativo y del archivo de fallback.
pub fn borrar_token_seguro() -> Result<(), String> {
    borrar_secreto_seguro(USER_KEY, ARCHIVO_FALLBACK)
}

// ---------------------------------------------------------------------------
// Almacenamiento seguro de Frase de Paso y Credenciales Git (Entrega 8: RF-INT-05, INV-16)
// Almacenamiento en el llavero del SO con respaldo cifrado local autenticado ante falta de keyring
// ---------------------------------------------------------------------------

pub fn guardar_frase_paso_sync(frase: &str) -> Result<(), String> {
    guardar_secreto_seguro(
        KEY_FRASE_PASO,
        ARCHIVO_FRASE_PASO,
        frase,
        "frase de paso sync",
    )
}

pub fn recuperar_frase_paso_sync() -> Option<String> {
    recuperar_secreto_seguro(KEY_FRASE_PASO, ARCHIVO_FRASE_PASO)
}

pub fn borrar_frase_paso_sync() -> Result<(), String> {
    borrar_secreto_seguro(KEY_FRASE_PASO, ARCHIVO_FRASE_PASO)
}

pub fn guardar_credenciales_git_sync(creds: &str) -> Result<(), String> {
    guardar_secreto_seguro(
        KEY_GIT_CREDS,
        ARCHIVO_GIT_CREDS,
        creds,
        "credenciales Git sync",
    )
}

pub fn recuperar_credenciales_git_sync() -> Option<String> {
    recuperar_secreto_seguro(KEY_GIT_CREDS, ARCHIVO_GIT_CREDS)
}

pub fn borrar_credenciales_git_sync() -> Result<(), String> {
    borrar_secreto_seguro(KEY_GIT_CREDS, ARCHIVO_GIT_CREDS)
}

#[cfg(test)]
fn guardar_en_fallback(token: &str) -> Result<(), String> {
    guardar_en_archivo(ARCHIVO_FALLBACK, token)
}

#[cfg(test)]
fn recuperar_de_fallback() -> Option<String> {
    recuperar_de_archivo(ARCHIVO_FALLBACK)
}

#[cfg(test)]
fn borrar_de_fallback() -> Result<(), String> {
    borrar_de_archivo(ARCHIVO_FALLBACK)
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

    #[test]
    fn test_ciclo_frase_paso_y_credenciales_git_respaldo_seguro() {
        let _guardia = BLOQUEO.lock().unwrap();
        let frase = "frase_super_secreta_de_sincronizacion";
        let creds = "usuario:token_git_pat";

        assert!(guardar_frase_paso_sync(frase).is_ok());
        assert_eq!(recuperar_frase_paso_sync().as_deref(), Some(frase));
        assert!(borrar_frase_paso_sync().is_ok());
        assert_eq!(recuperar_frase_paso_sync(), None);

        assert!(guardar_credenciales_git_sync(creds).is_ok());
        assert_eq!(recuperar_credenciales_git_sync().as_deref(), Some(creds));
        assert!(borrar_credenciales_git_sync().is_ok());
        assert_eq!(recuperar_credenciales_git_sync(), None);
    }
}
