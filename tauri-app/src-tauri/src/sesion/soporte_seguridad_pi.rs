// Funciones cocreadas con pi y revisadas para la Entrega 10.
use sha2::{Digest, Sha256};

pub fn derivar_clave_fallback(app_id: &str, contexto_usuario: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(app_id.as_bytes());
    hasher.update(b"\0");
    hasher.update(contexto_usuario.as_bytes());
    let result = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&result);
    key
}

pub fn formatear_version_semver(version: &str) -> String {
    let trimmed = version.trim();
    let mut version_sin_prefijo = trimmed;

    while version_sin_prefijo.starts_with('v') {
        version_sin_prefijo = &version_sin_prefijo[1..];
    }

    format!("v{}", version_sin_prefijo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mismos_parametros_producen_clave_igual() {
        assert_eq!(
            derivar_clave_fallback("mi_app", "usuario123"),
            derivar_clave_fallback("mi_app", "usuario123"),
        );
    }

    #[test]
    fn cambiar_contexto_produce_clave_diferente() {
        assert_ne!(
            derivar_clave_fallback("mi_app", "usuario1"),
            derivar_clave_fallback("mi_app", "usuario2"),
        );
    }

    #[test]
    fn version_sin_prefijo() {
        assert_eq!(formatear_version_semver(" 1.0.0 "), "v1.0.0");
    }

    #[test]
    fn version_con_prefijo_simple() {
        assert_eq!(formatear_version_semver("v1.2.3"), "v1.2.3");
    }

    #[test]
    fn version_con_prefijos_multiples() {
        assert_eq!(formatear_version_semver("vv1.2.3-beta.1"), "v1.2.3-beta.1",);
    }
}
