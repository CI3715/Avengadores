use crate::{dtos::RegistroRequestDto, errores::ApiError};

pub const MAX_CONTRASENA_BYTES: usize = 1024;

pub fn validar_registro(dto: &RegistroRequestDto) -> Result<(), ApiError> {
    let nombre = &dto.nombre_de_usuario;

    if !(3..=30).contains(&nombre.len())
        || !nombre
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'.' || c == b'_')
    {
        return Err(ApiError::validacion(
            "El usuario debe tener entre 3 y 30 caracteres: a-z, 0-9, punto o guion bajo.",
            "nombre_de_usuario",
        ));
    }

    if dto.nombre_visible.trim().chars().count() > 100 {
        return Err(ApiError::validacion(
            "El nombre visible admite hasta 100 caracteres.",
            "nombre_visible",
        ));
    }
    if dto.contrasena.len() > MAX_CONTRASENA_BYTES {
        return Err(ApiError::validacion(
            "La contraseña admite hasta 1024 bytes UTF-8.",
            "contrasena",
        ));
    }
    if dto.nombre_visible.trim().is_empty() {
        return Err(ApiError::validacion(
            "El nombre visible es obligatorio.",
            "nombre_visible",
        ));
    }

    if dto.contrasena.chars().count() < 10 {
        return Err(ApiError::validacion(
            "La contraseña debe tener al menos 10 caracteres.",
            "contrasena",
        ));
    }

    if !validar_correo(dto.correo.trim()) {
        return Err(ApiError::validacion(
            "Formato de correo electrónico inválido.",
            "correo",
        ));
    }

    Ok(())
}

pub fn validar_correo(correo: &str) -> bool {
    if correo.len() > 254
        || !correo.is_ascii()
        || correo
            .bytes()
            .any(|c| c.is_ascii_whitespace() || c.is_ascii_control())
    {
        return false;
    }

    let Some((local, dominio)) = correo.split_once('@') else {
        return false;
    };

    if local.is_empty()
        || local.len() > 64
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
        || !local
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b".!#$%&'*+-/=?^_`{|}~".contains(&c))
    {
        return false;
    }

    dominio.contains('.')
        && dominio.split('.').all(|parte| {
            !parte.is_empty()
                && parte.len() <= 63
                && !parte.starts_with('-')
                && !parte.ends_with('-')
                && parte
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
}

/// Valida y normaliza el código de moneda de un grupo (de 3 a 5 letras, normalizado a mayúsculas).
/// Generada mediante IA pi del laboratorio para Entrega 6 (RF-COM-01).
pub fn validar_moneda_grupo(moneda: &str) -> Result<String, String> {
    let codigo = moneda.trim();
    if !(3..=5).contains(&codigo.len()) || !codigo.bytes().all(|c| c.is_ascii_alphabetic()) {
        return Err("La moneda debe contener entre 3 y 5 letras (A-Z)".to_string());
    }
    Ok(codigo.to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validar_moneda_grupo() {
        assert_eq!(validar_moneda_grupo("USD").unwrap(), "USD");
        assert_eq!(validar_moneda_grupo("ves").unwrap(), "VES");
        assert_eq!(validar_moneda_grupo(" EUR ").unwrap(), "EUR");
        assert!(validar_moneda_grupo("").is_err());
        assert_eq!(validar_moneda_grupo(" usdt ").unwrap(), "USDT");
        assert_eq!(validar_moneda_grupo("ABCDE").unwrap(), "ABCDE");
        assert!(validar_moneda_grupo("US").is_err());
        assert!(validar_moneda_grupo("ABCDEF").is_err());
        assert!(validar_moneda_grupo("U1D").is_err());
        assert!(validar_moneda_grupo("U$D").is_err());
    }
}
