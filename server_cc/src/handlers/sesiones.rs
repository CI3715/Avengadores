use std::sync::OnceLock;

use axum::{
    extract::{rejection::JsonRejection, State},
    http::StatusCode,
    Json,
};

use crate::{
    auth::{generar_token, hashear_password, verificar_password},
    db,
    dtos::{LoginRequestDto, LoginRespuestaDto},
    errores::ApiError,
    AppState,
};

static HASH_ALTERNATIVO: OnceLock<Result<String, String>> = OnceLock::new();

pub async fn iniciar_sesion(
    State(state): State<AppState>,
    entrada: Result<Json<LoginRequestDto>, JsonRejection>,
) -> Result<Json<LoginRespuestaDto>, ApiError> {
    tokio::task::spawn_blocking(move || {
        let Json(dto) = entrada.map_err(|_| {
            ApiError::nuevo(
                StatusCode::BAD_REQUEST,
                "JSON_INVALIDO",
                "Se requiere un JSON con correo y contrasena como texto.",
                None,
            )
        })?;

        if dto.contrasena.len() > crate::validaciones::MAX_CONTRASENA_BYTES
            || dto.correo.len() > 254
        {
            return Err(ApiError::credenciales());
        }
        let correo = dto.correo.trim().to_lowercase();
        let usuario =
            db::buscar_por_correo(&state.pool, &correo).map_err(|_| ApiError::interno())?;

        // También se verifica un hash cuando el correo no existe.
        // Así, ese caso no omite el trabajo costoso de Argon2id.
        let alternativo =
            HASH_ALTERNATIVO.get_or_init(|| hashear_password("credencial-interna-de-comparacion"));
        let alternativo = alternativo.as_ref().map_err(|_| ApiError::interno())?;
        let hash = usuario
            .as_ref()
            .map(|usuario| usuario.password_hash.as_str())
            .unwrap_or(alternativo.as_str());
        let coincide = verificar_password(&dto.contrasena, hash);
        let usuario = if coincide { usuario } else { None };

        let usuario = usuario.ok_or_else(ApiError::credenciales)?;

        let (token, expira_en) = generar_token(
            &usuario.id,
            &usuario.username,
            &state.config.jwt_secret,
            state.config.jwt_expiracion_minutos,
        )
        .map_err(|_| ApiError::interno())?;

        Ok(Json(LoginRespuestaDto {
            token,
            expira_en,
            usuario: usuario.into(),
        }))
    })
    .await
    .map_err(|_| ApiError::interno())?
}
