use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

use chacha20poly1305::aead::{rand_core::RngCore, OsRng};

use super::{
    cifrado_fallback::{cifrar_token, descifrar_token},
    soporte_seguridad_pi::derivar_clave_fallback,
};

fn ruta_semilla(ruta_token: &Path) -> PathBuf {
    ruta_token.with_extension("semilla")
}

#[cfg(unix)]
fn asegurar_permisos_unix_privados(ruta: &Path, es_directorio: bool) {
    use std::os::unix::fs::PermissionsExt;
    let modo = if es_directorio { 0o700 } else { 0o600 };
    let _ = fs::set_permissions(ruta, fs::Permissions::from_mode(modo));
}

#[cfg(not(unix))]
fn asegurar_permisos_unix_privados(_ruta: &Path, _es_directorio: bool) {}

#[cfg(windows)]
mod dpapi_win {
    use core::ffi::c_void;
    use std::ptr;

    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

    #[repr(C)]
    struct DataBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(
            p_data_in: *const DataBlob,
            sz_data_descr: *const u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *mut c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;

        fn CryptUnprotectData(
            p_data_in: *const DataBlob,
            ppsz_data_descr: *mut *mut u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *mut c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(hmem: *mut c_void) -> *mut c_void;
    }

    pub(super) fn proteger(datos: &[u8]) -> Result<Vec<u8>, String> {
        let len_u32 =
            u32::try_from(datos.len()).map_err(|_| "Datos demasiado grandes".to_string())?;
        let entrada = DataBlob {
            cb_data: len_u32,
            pb_data: datos.as_ptr().cast_mut(),
        };
        let mut salida = DataBlob {
            cb_data: 0,
            pb_data: ptr::null_mut(),
        };
        // SAFETY: Todos los punteros son válidos durante la llamada síncrona y salida se libera con LocalFree.
        let ok = unsafe {
            CryptProtectData(
                &entrada,
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut salida,
            )
        };
        if ok == 0 || salida.pb_data.is_null() {
            return Err("No se pudo proteger la semilla con DPAPI".into());
        }
        // SAFETY: salida.pb_data fue asignado por CryptProtectData con cb_data bytes válidos.
        let bytes =
            unsafe { std::slice::from_raw_parts(salida.pb_data, salida.cb_data as usize).to_vec() };
        unsafe {
            LocalFree(salida.pb_data.cast());
        }
        Ok(bytes)
    }

    pub(super) fn desproteger(datos: &[u8]) -> Result<Vec<u8>, String> {
        let len_u32 = u32::try_from(datos.len()).map_err(|_| "Datos inválidos".to_string())?;
        let entrada = DataBlob {
            cb_data: len_u32,
            pb_data: datos.as_ptr().cast_mut(),
        };
        let mut salida = DataBlob {
            cb_data: 0,
            pb_data: ptr::null_mut(),
        };
        // SAFETY: Todos los punteros son válidos durante la llamada síncrona y salida se libera con LocalFree.
        let ok = unsafe {
            CryptUnprotectData(
                &entrada,
                ptr::null_mut(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut salida,
            )
        };
        if ok == 0 || salida.pb_data.is_null() {
            return Err("No se pudo desproteger la semilla DPAPI".into());
        }
        // SAFETY: salida.pb_data fue asignado por CryptUnprotectData con cb_data bytes válidos.
        let bytes =
            unsafe { std::slice::from_raw_parts(salida.pb_data, salida.cb_data as usize).to_vec() };
        unsafe {
            LocalFree(salida.pb_data.cast());
        }
        Ok(bytes)
    }
}

fn contexto_entorno_local() -> String {
    let usuario = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_default();
    let machine_id = fs::read_to_string("/etc/machine-id")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    format!("{}:{}", usuario.trim(), machine_id)
}

fn leer_clave(ruta_token: &Path) -> Result<[u8; 32], String> {
    let contenido_semilla = fs::read(ruta_semilla(ruta_token))
        .map_err(|_| "No se pudo leer la semilla local de sesión".to_string())?;

    #[cfg(windows)]
    let semilla = dpapi_win::desproteger(&contenido_semilla)?;
    #[cfg(not(windows))]
    let semilla = contenido_semilla;

    if semilla.len() != 32 {
        return Err("La semilla local de sesión no es válida".into());
    }

    let hex_semilla = semilla
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let contexto = format!("{}:{}", hex_semilla, contexto_entorno_local());

    Ok(derivar_clave_fallback(env!("CARGO_PKG_NAME"), &contexto))
}

fn obtener_o_crear_clave(ruta_token: &Path) -> Result<[u8; 32], String> {
    if let Some(padre) = ruta_token.parent() {
        let _ = fs::create_dir_all(padre);
        asegurar_permisos_unix_privados(padre, true);
    }

    let ruta = ruta_semilla(ruta_token);
    if ruta.exists() {
        asegurar_permisos_unix_privados(&ruta, false);
        return leer_clave(ruta_token);
    }

    let mut semilla = [0u8; 32];
    OsRng
        .try_fill_bytes(&mut semilla)
        .map_err(|_| "No se pudo generar la semilla local".to_string())?;

    #[cfg(windows)]
    let bytes_semilla = dpapi_win::proteger(&semilla)?;
    #[cfg(not(windows))]
    let bytes_semilla = semilla.to_vec();

    let mut opciones = OpenOptions::new();
    opciones.write(true).create_new(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opciones.mode(0o600);
    }

    match opciones.open(&ruta) {
        Ok(mut archivo) => {
            archivo
                .write_all(&bytes_semilla)
                .and_then(|_| archivo.sync_all())
                .map_err(|_| "No se pudo guardar la semilla local".to_string())?;
            asegurar_permisos_unix_privados(&ruta, false);
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => return Err("No se pudo crear la semilla local".into()),
    }

    leer_clave(ruta_token)
}

pub(super) fn guardar(ruta: &Path, token: &str) -> Result<(), String> {
    let clave = obtener_o_crear_clave(ruta)?;
    let datos = cifrar_token(token, &clave)?;

    let mut opciones = OpenOptions::new();
    opciones.write(true).create(true).truncate(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opciones.mode(0o600);
    }

    let mut archivo = opciones
        .open(ruta)
        .map_err(|_| "No se pudo abrir el archivo de sesión".to_string())?;

    archivo
        .write_all(&datos)
        .and_then(|_| archivo.sync_all())
        .map_err(|_| "No se pudo guardar la sesión cifrada".to_string())?;
    asegurar_permisos_unix_privados(ruta, false);
    Ok(())
}

pub(super) fn recuperar(ruta: &Path) -> Option<String> {
    let datos = fs::read(ruta).ok()?;
    let clave = leer_clave(ruta).ok()?;
    descifrar_token(&datos, &clave)
}

pub(super) fn borrar(ruta: &Path) -> Result<(), String> {
    let mut fallo = false;
    for archivo in [ruta.to_path_buf(), ruta_semilla(ruta)] {
        if let Err(error) = fs::remove_file(archivo) {
            if error.kind() != std::io::ErrorKind::NotFound {
                fallo = true;
            }
        }
    }

    if fallo {
        Err("No se pudo eliminar completamente la sesión local".into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archivo_cifrado_persiste_rechaza_manipulacion_y_se_borra() {
        let directorio = std::env::temp_dir().join(format!("cc-sesion-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&directorio).unwrap();
        let ruta = directorio.join(".token_sesion_fallback");
        let token = "eyJhbGciOiJIUzI1NiJ9.prueba_inventada.firma";

        guardar(&ruta, token).unwrap();

        let datos = fs::read(&ruta).unwrap();
        assert!(!datos.windows(token.len()).any(|p| p == token.as_bytes()));
        assert!(ruta_semilla(&ruta).exists());
        assert_eq!(recuperar(&ruta).as_deref(), Some(token));

        // Una nueva escritura conserva la clave y genera otro nonce.
        guardar(&ruta, token).unwrap();
        assert_ne!(datos, fs::read(&ruta).unwrap());
        assert_eq!(recuperar(&ruta).as_deref(), Some(token));

        let mut manipulados = fs::read(&ruta).unwrap();
        let ultimo = manipulados.len() - 1;
        manipulados[ultimo] ^= 1;
        fs::write(&ruta, manipulados).unwrap();
        assert_eq!(recuperar(&ruta), None);

        // Un archivo antiguo en texto plano no se acepta como sesión.
        fs::write(&ruta, token).unwrap();
        assert_eq!(recuperar(&ruta), None);

        borrar(&ruta).unwrap();
        assert!(!ruta.exists());
        assert!(!ruta_semilla(&ruta).exists());
        assert_eq!(recuperar(&ruta), None);
        borrar(&ruta).unwrap();

        fs::remove_dir_all(directorio).unwrap();
    }
}
