use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    AppState,
    auth::{AuthUser, hashear_password},
    db::{self, UsuarioDb},
    dtos::{RegistroRequestDto, UsuarioRespuestaDto},
    errores::ApiError,
    validaciones::validar_registro,
};

pub async fn registrar_usuario(
    State(state): State<AppState>,
    entrada: Result<Json<RegistroRequestDto>, JsonRejection>,
) -> Result<(StatusCode, Json<UsuarioRespuestaDto>), ApiError> {
    let Json(dto) = entrada.map_err(|_| {
        ApiError::nuevo(
            StatusCode::BAD_REQUEST,
            "JSON_INVALIDO",
            "Se requiere un JSON con todos los campos del registro como texto.",
            None,
        )
    })?;

    validar_registro(&dto)?;

    let correo_normalizado = dto.correo.trim().to_lowercase();

    if db::buscar_por_correo(&state.pool, &correo_normalizado)
        .map_err(|_| ApiError::interno())?
        .is_some()
    {
        return Err(ApiError::duplicado("correo"));
    }

    if db::buscar_por_username(&state.pool, &dto.nombre_de_usuario)
        .map_err(|_| ApiError::interno())?
        .is_some()
    {
        return Err(ApiError::duplicado("nombre_de_usuario"));
    }

    let contrasena = dto.contrasena;
    let password_hash = tokio::task::spawn_blocking(move || hashear_password(&contrasena))
        .await
        .map_err(|_| ApiError::interno())?
        .map_err(|_| ApiError::interno())?;

    let usuario = UsuarioDb {
        id: Uuid::new_v4().to_string(),
        username: dto.nombre_de_usuario,
        nombre_visible: dto.nombre_visible.trim().to_owned(),
        correo_normalizado,
        correo_original: dto.correo.trim().to_owned(),
        password_hash,
        creado_en: Utc::now().to_rfc3339(),
    };

    if let Err(error) = db::insertar_usuario(&state.pool, &usuario) {
        // Otra solicitud pudo registrar los mismos datos mientras se
        // calculaba el hash. La restricción UNIQUE protege la inserción.
        if matches!(
            error,
            rusqlite::Error::SqliteFailure(ref detalle, _)
                if detalle.code == rusqlite::ErrorCode::ConstraintViolation
        ) {
            if db::buscar_por_correo(&state.pool, &usuario.correo_normalizado)
                .map_err(|_| ApiError::interno())?
                .is_some()
            {
                return Err(ApiError::duplicado("correo"));
            }

            if db::buscar_por_username(&state.pool, &usuario.username)
                .map_err(|_| ApiError::interno())?
                .is_some()
            {
                return Err(ApiError::duplicado("nombre_de_usuario"));
            }
        }

        return Err(ApiError::interno());
    }

    Ok((StatusCode::CREATED, Json(usuario.into())))
}

pub async fn obtener_perfil(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> Result<Json<UsuarioRespuestaDto>, ApiError> {
    let usuario = db::buscar_por_id(&state.pool, &claims.sub)
        .map_err(|_| ApiError::interno())?
        .ok_or_else(ApiError::no_autorizado)?;

    Ok(Json(usuario.into()))
}
