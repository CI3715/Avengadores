use crate::{dtos::RegistroRequestDto, errores::ApiError};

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
