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

fn leer_clave(ruta_token: &Path) -> Result<[u8; 32], String> {
    let semilla = fs::read(ruta_semilla(ruta_token))
        .map_err(|_| "No se pudo leer la semilla local de sesión".to_string())?;

    if semilla.len() != 32 {
        return Err("La semilla local de sesión no es válida".into());
    }

    let contexto = semilla
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();

    Ok(derivar_clave_fallback(env!("CARGO_PKG_NAME"), &contexto))
}

fn obtener_o_crear_clave(ruta_token: &Path) -> Result<[u8; 32], String> {
    let ruta = ruta_semilla(ruta_token);
    if ruta.exists() {
        return leer_clave(ruta_token);
    }

    let mut semilla = [0u8; 32];
    OsRng
        .try_fill_bytes(&mut semilla)
        .map_err(|_| "No se pudo generar la semilla local".to_string())?;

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
                .write_all(&semilla)
                .and_then(|_| archivo.sync_all())
                .map_err(|_| "No se pudo guardar la semilla local".to_string())?;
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
        .map_err(|_| "No se pudo guardar la sesión cifrada".to_string())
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
