use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use rand_core::OsRng;

/// Genera un hash criptográfico lento usando el algoritmo Argon2id con una sal única aleatoria.
///
/// Requerimiento RNF-05:
/// La contraseña nunca se almacena en texto plano ni de forma recuperable.
/// Cada llamada genera una sal criptográfica independiente con `OsRng`, de modo que dos contraseñas
/// idénticas producen hashes completamente distintos.
pub fn hashear_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|e| format!("Error interno al derivar hash de contraseña: {}", e))
}

/// Verifica si una contraseña en texto plano coincide con el hash almacenado en base de datos.
///
/// Emplea comparación segura de tiempo constante para prevenir ataques de temporización (timing attacks).
/// Retorna `false` inmediatamente si el hash almacenado está malformado o si la contraseña no coincide.
pub fn verificar_password(password: &str, hash_almacenado: &str) -> bool {
    let parsed_hash = match PasswordHash::new(hash_almacenado) {
        Ok(h) => h,
        Err(_) => return false,
    };

    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
}
