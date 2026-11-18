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

/// Formatea el concepto descriptivo del cambio para un gasto grupal.
///
/// # Arguments
/// * `grupo` - Nombre del grupo
/// * `gasto` - Concepto/descripción del gasto
///
/// # Returns
/// * `String` - Concepto formateado con el esquema: "Gasto en {grupo}: {gasto}"
pub fn formatear_concepto_cambio(grupo: &str, gasto: &str) -> String {
    format!("Gasto en {}: {}", grupo.trim(), gasto.trim())
}

/// Evalúa el próximo cursor secuencial y determina si existen más elementos disponibles.
///
/// # Arguments
/// * `total_obtenidos` - Cantidad de registros obtenidos en la consulta actual
/// * `limite` - Límite de registros solicitados por página
/// * `ultimo_pos` - Posición del último registro retornado (si la lista no estuvo vacía)
/// * `cursor_previo` - Cursor enviado en la petición previa
///
/// # Returns
/// * `(i64, bool)` - Tupla con (proximo_cursor, hay_mas)
pub fn evaluar_limite_cursor(
    total_obtenidos: usize,
    limite: usize,
    ultimo_pos: Option<i64>,
    cursor_previo: i64,
) -> (i64, bool) {
    let proximo_cursor = ultimo_pos.unwrap_or(cursor_previo);
    let hay_mas = total_obtenidos == limite;
    (proximo_cursor, hay_mas)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderMap;
    use axum::http::header::HeaderValue;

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

        assert_eq!(extraer_idempotency_key(&headers), Some("abc123".to_string()));
    }

    #[test]
    fn test_extraer_idempotency_key_con_espacios_en_blanco() {
        let mut headers = HeaderMap::new();
        headers.insert("Idempotency-Key", HeaderValue::from_static("  abc123  "));

        assert_eq!(extraer_idempotency_key(&headers), Some("abc123".to_string()));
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

    #[test]
    fn test_formatear_concepto_cambio() {
        assert_eq!(
            formatear_concepto_cambio("  alimentación  ", "compra de pan"),
            "Gasto en alimentación: compra de pan"
        );

        assert_eq!(
            formatear_concepto_cambio("transporte", "  taxi  "),
            "Gasto en transporte: taxi"
        );

        assert_eq!(
            formatear_concepto_cambio("  salud  ", "  medicina  "),
            "Gasto en salud: medicina"
        );

        assert_eq!(
            formatear_concepto_cambio("ocio", "juego"),
            "Gasto en ocio: juego"
        );
    }

    #[test]
    fn test_evaluar_limite_cursor() {
        assert_eq!(
            evaluar_limite_cursor(0, 10, None, 5),
            (5, false)
        );

        assert_eq!(
            evaluar_limite_cursor(3, 10, Some(8), 5),
            (8, false)
        );

        assert_eq!(
            evaluar_limite_cursor(10, 10, Some(15), 5),
            (15, true)
        );
    }
}
