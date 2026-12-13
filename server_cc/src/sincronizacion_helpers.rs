//! Helpers atómicos de sincronización e idempotencia co-creados con la IA pi (ADR-17).

use axum::http::HeaderMap;
use sha2::{Digest, Sha256};

/// Calcula el hash SHA256 de los datos proporcionados y lo retorna en formato hexadecimal minúsculas.
///
/// # Arguments
/// * `payload` - Un slice de bytes que se va a hashear
///
/// # Returns
/// * `String` - La representación hexadecimal del hash SHA256 en minúsculas
pub fn calcular_hash_sha256(payload: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(payload);
    let result = hasher.finalize();
    format!("{:x}", result)
}

/// Extrae la clave de idempotencia del encabezado 'Idempotency-Key' si existe y es válido.
///
/// # Arguments
/// * `headers` - Mapa de encabezados HTTP
///
/// # Returns
/// * `Option<String>` - La clave de idempotencia sin espacios en blanco si existe y no está vacía, None de lo contrario
pub fn extraer_idempotency_key(headers: &HeaderMap) -> Option<String> {
    headers
        .get("Idempotency-Key")
        .and_then(|value| value.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::header::HeaderValue;
    use axum::http::HeaderMap;

    #[test]
    fn test_calcular_hash_sha256() {
        // Test con cadena vacía
        assert_eq!(
            calcular_hash_sha256(&[]),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );

        // Test con "hello world"
        assert_eq!(
            calcular_hash_sha256(b"hello world"),
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"
        );

        // Test con "rust"
        assert_eq!(
            calcular_hash_sha256(b"rust"),
            "521fe5c9ece1aa1f8b66228171598263574aefc6fa4ba06a61747ec81ee9f5a3"
        );
    }

    #[test]
    fn test_extraer_idempotency_key_con_clave_valida() {
        let mut headers = HeaderMap::new();
        headers.insert("Idempotency-Key", HeaderValue::from_static("abc123"));

        assert_eq!(
            extraer_idempotency_key(&headers),
            Some("abc123".to_string())
        );
    }

    #[test]
    fn test_extraer_idempotency_key_con_espacios_en_blanco() {
        let mut headers = HeaderMap::new();
        headers.insert("Idempotency-Key", HeaderValue::from_static("  abc123  "));

        assert_eq!(
            extraer_idempotency_key(&headers),
            Some("abc123".to_string())
        );
    }

    #[test]
    fn test_extraer_idempotency_key_con_clave_vacia() {
        let mut headers = HeaderMap::new();
        headers.insert("Idempotency-Key", HeaderValue::from_static(""));

        assert_eq!(extraer_idempotency_key(&headers), None);
    }

    #[test]
    fn test_extraer_idempotency_key_con_espacios_solos() {
        let mut headers = HeaderMap::new();
        headers.insert("Idempotency-Key", HeaderValue::from_static("   "));

        assert_eq!(extraer_idempotency_key(&headers), None);
    }

    #[test]
    fn test_extraer_idempotency_key_sin_encabezado() {
        let headers = HeaderMap::new();

        assert_eq!(extraer_idempotency_key(&headers), None);
    }

    #[test]
    fn test_extraer_idempotency_key_con_encabezado_invalido() {
        let mut headers = HeaderMap::new();
        let header_value = HeaderValue::from_bytes(b"\xFF\xFE").unwrap();
        headers.insert("Idempotency-Key", header_value);

        assert_eq!(extraer_idempotency_key(&headers), None);
    }
}
