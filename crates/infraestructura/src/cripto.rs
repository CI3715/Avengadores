use aplicacion::{errores::ErrorAplicacion, puertos::CifradorRespaldo};
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305, XNonce,
};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};

pub const MAGIC_BYTES: &[u8; 4] = b"CCBK";
pub const VERSION_SOPORTADA: u8 = 0x01;
pub const HEADER_LEN: usize = 73;
pub const SALT_LEN: usize = 32;
pub const NONCE_LEN: usize = 24;
pub const MSG_ERROR_CIFRADO: &str = "Frase de paso incorrecta o archivo dañado";

/// Parámetros de derivación de claves con Argon2id (INV-16 / RNF-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParametrosKdf {
    pub memoria_kib: u32,
    pub iteraciones: u32,
    pub paralelismo: u32,
}

impl Default for ParametrosKdf {
    fn default() -> Self {
        Self {
            memoria_kib: 65536, // 64 MB
            iteraciones: 3,
            paralelismo: 4,
        }
    }
}

pub const MIN_MEMORIA_KIB: u32 = 8 * 1024;
pub const MAX_MEMORIA_KIB: u32 = 256 * 1024;
pub const MIN_ITERACIONES: u32 = 1;
pub const MAX_ITERACIONES: u32 = 16;
pub const MIN_PARALELISMO: u32 = 1;
pub const MAX_PARALELISMO: u32 = 16;

fn limpiar_clave(key: &mut [u8; 32]) {
    for byte in key.iter_mut() {
        // SAFETY: puntero válido a elemento propio de `key` para evitar que el compilador elimine el borrado.
        unsafe { std::ptr::write_volatile(byte, 0) };
    }
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
}

/// Deriva una clave simétrica de 32 bytes (256 bits) usando Argon2id v19 (RFC 9106).
pub fn derivar_clave_argon2id(
    passphrase: &str,
    salt: &[u8; SALT_LEN],
    params: &ParametrosKdf,
) -> Result<[u8; 32], String> {
    if !(MIN_MEMORIA_KIB..=MAX_MEMORIA_KIB).contains(&params.memoria_kib)
        || !(MIN_ITERACIONES..=MAX_ITERACIONES).contains(&params.iteraciones)
        || !(MIN_PARALELISMO..=MAX_PARALELISMO).contains(&params.paralelismo)
    {
        return Err(MSG_ERROR_CIFRADO.to_string());
    }

    let kdf_params = Params::new(
        params.memoria_kib,
        params.iteraciones,
        params.paralelismo,
        Some(32),
    )
    .map_err(|_| MSG_ERROR_CIFRADO.to_string())?;

    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, kdf_params);
    let mut key = [0u8; 32];
    argon2
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|_| MSG_ERROR_CIFRADO.to_string())?;
    Ok(key)
}

/// Cifra un payload con XChaCha20-Poly1305 generando un nonce aleatorio de 192 bits (24 bytes).
pub fn cifrar_payload(
    key: &[u8; 32],
    plaintext: &[u8],
) -> Result<(Vec<u8>, [u8; NONCE_LEN]), String> {
    let mut nonce_bytes = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce_bytes);

    let cipher = XChaCha20Poly1305::new(key.into());
    let ciphertext = cipher
        .encrypt(XNonce::from_slice(&nonce_bytes), plaintext)
        .map_err(|_| MSG_ERROR_CIFRADO.to_string())?;

    Ok((ciphertext, nonce_bytes))
}

/// Descifra un payload con XChaCha20-Poly1305 y verifica la autenticidad del tag Poly1305.
pub fn descifrar_payload(
    key: &[u8; 32],
    nonce: &[u8; NONCE_LEN],
    ciphertext: &[u8],
) -> Result<Vec<u8>, String> {
    let cipher = XChaCha20Poly1305::new(key.into());
    cipher
        .decrypt(XNonce::from_slice(nonce), ciphertext)
        .map_err(|_| MSG_ERROR_CIFRADO.to_string())
}

/// Empaqueta un buffer de datos en el formato canónico cifrado de Cuentas Claras.
/// Cabecera binaria en claro (73 bytes):
/// - [0..4]   : Magic bytes b"CCBK"
/// - [4..5]   : Versión de formato 0x01
/// - [5..9]   : memoria_kib (u32 LE)
/// - [9..13]  : iteraciones (u32 LE)
/// - [13..17] : paralelismo (u32 LE)
/// - [17..49] : Sal aleatoria Argon2id (32 bytes)
/// - [49..73] : Nonce aleatorio XChaCha20 (24 bytes)
/// - [73..]   : Ciphertext + Auth Tag Poly1305
pub fn empaquetar_archivo_cifrado(plaintext: &[u8], passphrase: &str) -> Result<Vec<u8>, String> {
    let mut salt = [0u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);

    let params = ParametrosKdf::default();
    let mut key = derivar_clave_argon2id(passphrase, &salt, &params)?;
    let res = cifrar_payload(&key, plaintext);
    limpiar_clave(&mut key);
    let (ciphertext, nonce) = res?;

    let mut resultado = Vec::with_capacity(HEADER_LEN + ciphertext.len());
    resultado.extend_from_slice(MAGIC_BYTES);
    resultado.push(VERSION_SOPORTADA);
    resultado.extend_from_slice(&params.memoria_kib.to_le_bytes());
    resultado.extend_from_slice(&params.iteraciones.to_le_bytes());
    resultado.extend_from_slice(&params.paralelismo.to_le_bytes());
    resultado.extend_from_slice(&salt);
    resultado.extend_from_slice(&nonce);
    resultado.extend_from_slice(&ciphertext);

    Ok(resultado)
}

/// Desempaqueta y descifra un archivo de respaldo o lote verificando integridad y versión.
pub fn desempaquetar_archivo_cifrado(
    datos_archivo: &[u8],
    passphrase: &str,
) -> Result<Vec<u8>, String> {
    // 73 bytes de encabezado + 16 bytes mínimos de tag Poly1305
    if datos_archivo.len() < HEADER_LEN + 16 {
        return Err(MSG_ERROR_CIFRADO.to_string());
    }

    if &datos_archivo[0..4] != MAGIC_BYTES {
        return Err(MSG_ERROR_CIFRADO.to_string());
    }

    let version = datos_archivo[4];
    if version != VERSION_SOPORTADA {
        return Err(format!(
            "Versión de formato no soportada (archivo tiene versión {}, aplicación soporta {})",
            version, VERSION_SOPORTADA
        ));
    }

    let memoria_kib = u32::from_le_bytes(
        datos_archivo[5..9]
            .try_into()
            .map_err(|_| MSG_ERROR_CIFRADO.to_string())?,
    );
    let iteraciones = u32::from_le_bytes(
        datos_archivo[9..13]
            .try_into()
            .map_err(|_| MSG_ERROR_CIFRADO.to_string())?,
    );
    let paralelismo = u32::from_le_bytes(
        datos_archivo[13..17]
            .try_into()
            .map_err(|_| MSG_ERROR_CIFRADO.to_string())?,
    );

    let params = ParametrosKdf {
        memoria_kib,
        iteraciones,
        paralelismo,
    };

    let mut salt = [0u8; SALT_LEN];
    salt.copy_from_slice(&datos_archivo[17..49]);

    let mut nonce = [0u8; NONCE_LEN];
    nonce.copy_from_slice(&datos_archivo[49..73]);

    let ciphertext = &datos_archivo[73..];

    let mut key = derivar_clave_argon2id(passphrase, &salt, &params)?;
    let res = descifrar_payload(&key, &nonce, ciphertext);
    limpiar_clave(&mut key);
    res
}

/// Adaptador criptográfico XChaCha20-Poly1305 + Argon2id que implementa `CifradorRespaldo`.
#[derive(Debug, Default, Clone, Copy)]
pub struct CifradorXChaCha20;

impl CifradorRespaldo for CifradorXChaCha20 {
    fn cifrar(&self, plaintext: &[u8], passphrase: &str) -> Result<Vec<u8>, ErrorAplicacion> {
        if passphrase.is_empty() {
            return Err(ErrorAplicacion::Validacion {
                campo: "frase_paso",
                mensaje: "La frase de paso no puede estar vacía".to_string(),
            });
        }
        empaquetar_archivo_cifrado(plaintext, passphrase).map_err(|mensaje| {
            ErrorAplicacion::Validacion {
                campo: "archivo",
                mensaje,
            }
        })
    }

    fn descifrar(
        &self,
        datos_cifrados: &[u8],
        passphrase: &str,
    ) -> Result<Vec<u8>, ErrorAplicacion> {
        desempaquetar_archivo_cifrado(datos_cifrados, passphrase).map_err(|mensaje| {
            ErrorAplicacion::Validacion {
                campo: "archivo",
                mensaje,
            }
        })
    }

    fn esta_cifrado(&self, datos: &[u8]) -> bool {
        datos.starts_with(MAGIC_BYTES)
    }
}
