use chacha20poly1305::{
    aead::{rand_core::RngCore, Aead, OsRng, Payload},
    KeyInit, XChaCha20Poly1305, XNonce,
};

const CABECERA: &[u8] = b"CCSESION\x01";
const LONGITUD_NONCE: usize = 24;

pub(super) fn cifrar_token(token: &str, clave: &[u8; 32]) -> Result<Vec<u8>, String> {
    if token.trim().is_empty() {
        return Err("El token de sesión está vacío".into());
    }

    let cifrador = XChaCha20Poly1305::new(clave.into());
    let mut nonce = [0u8; LONGITUD_NONCE];
    OsRng
        .try_fill_bytes(&mut nonce)
        .map_err(|_| "No se pudo generar el nonce de sesión".to_string())?;

    let cifrado = cifrador
        .encrypt(
            XNonce::from_slice(&nonce),
            Payload {
                msg: token.as_bytes(),
                aad: CABECERA,
            },
        )
        .map_err(|_| "No se pudo cifrar la sesión".to_string())?;

    let mut resultado = Vec::with_capacity(CABECERA.len() + LONGITUD_NONCE + cifrado.len());
    resultado.extend_from_slice(CABECERA);
    resultado.extend_from_slice(&nonce);
    resultado.extend_from_slice(&cifrado);
    Ok(resultado)
}

pub(super) fn descifrar_token(datos: &[u8], clave: &[u8; 32]) -> Option<String> {
    let inicio_cifrado = CABECERA.len() + LONGITUD_NONCE;
    if datos.len() < inicio_cifrado + 16 || !datos.starts_with(CABECERA) {
        return None;
    }

    let nonce = XNonce::from_slice(&datos[CABECERA.len()..inicio_cifrado]);
    let cifrador = XChaCha20Poly1305::new(clave.into());
    let claro = cifrador
        .decrypt(
            nonce,
            Payload {
                msg: &datos[inicio_cifrado..],
                aad: CABECERA,
            },
        )
        .ok()?;

    let token = String::from_utf8(claro).ok()?;
    if token.trim().is_empty() {
        None
    } else {
        Some(token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recupera_token_sin_guardarlo_en_claro() {
        let token = "eyJhbGciOiJIUzI1NiJ9.token_inventado.firma";
        let clave = [42; 32];
        let datos = cifrar_token(token, &clave).unwrap();

        assert_eq!(descifrar_token(&datos, &clave).as_deref(), Some(token));
        assert!(!datos
            .windows(token.len())
            .any(|parte| parte == token.as_bytes()));
    }

    #[test]
    fn cada_escritura_usa_nonce_diferente() {
        let clave = [42; 32];
        let primero = cifrar_token("token_inventado", &clave).unwrap();
        let segundo = cifrar_token("token_inventado", &clave).unwrap();
        assert_ne!(primero, segundo);
    }

    #[test]
    fn rechaza_manipulacion_y_clave_incorrecta() {
        let clave = [42; 32];
        let mut datos = cifrar_token("token_inventado", &clave).unwrap();
        assert_eq!(descifrar_token(&datos, &[43; 32]), None);

        let ultimo = datos.len() - 1;
        datos[ultimo] ^= 1;
        assert_eq!(descifrar_token(&datos, &clave), None);
    }

    #[test]
    fn rechaza_archivos_truncados_y_texto_plano() {
        let datos = cifrar_token("token_inventado", &[42; 32]).unwrap();
        for longitud in 0..datos.len() {
            assert_eq!(descifrar_token(&datos[..longitud], &[42; 32]), None);
        }
        assert_eq!(descifrar_token(b"token_antiguo_en_claro", &[42; 32]), None);
    }
}
