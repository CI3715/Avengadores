use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

/// Estructura de claims incluida en el payload del JWT de sesión.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Claims {
    /// Identificador único del usuario (UUID)
    pub sub: String,
    /// Nombre de usuario registrado
    pub username: String,
    /// Timestamp UNIX de expiración (en segundos)
    pub exp: usize,
    /// Timestamp UNIX de emisión (en segundos)
    pub iat: usize,
}

/// Genera un token firmado con HMAC-SHA256 (HS256) y su fecha de expiración en formato RFC 3339.
///
/// Requerimiento RF-SOC-02, RES-07:
/// Emite una clave de acceso temporal con una vigencia predeterminada de 60 minutos
/// (o la cantidad de minutos configurada en el servidor).
pub fn generar_token(
    user_id: &str,
    username: &str,
    secret: &str,
    vigencia_mins: i64,
) -> Result<(String, String), String> {
    let now = Utc::now();
    let expiracion = now + Duration::minutes(vigencia_mins);

    let claims = Claims {
        sub: user_id.to_string(),
        username: username.to_string(),
        exp: expiracion.timestamp() as usize,
        iat: now.timestamp() as usize,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| format!("Error al firmar token de sesión: {}", e))?;

    Ok((token, expiracion.to_rfc3339()))
}

/// Valida un token JWT utilizando el secreto del servidor.
/// Verifica la firma digital y comprueba que la fecha actual no haya superado `exp`.
///
/// Retorna `Err` si el token fue manipulado, no tiene formato válido o ya expiró.
pub fn validar_token(token: &str, secret: &str) -> Result<Claims, String> {
    let mut validation = Validation::default();
    // Expiración estricta sin ventana de tolerancia (leeway = 0)
    // Permite que la prueba de demo de 1 minuto expire de forma inmediata y precisa.
    validation.leeway = 0;

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map_err(|e| format!("Token inválido o expirado: {}", e))?;

    Ok(token_data.claims)
}
