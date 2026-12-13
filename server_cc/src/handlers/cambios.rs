//! Handler para la sincronización de cambios del usuario (ADR-15, RF-COM-10).

use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};

use crate::{
    auth::AuthUser,
    db,
    dtos::{CambiosResponseDto, CursorParamsDto},
    errores::ApiError,
    AppState,
};

pub fn rutas() -> Router<AppState> {
    Router::new().route("/cambios", get(obtener_cambios))
}

pub async fn obtener_cambios(
    AuthUser(claims): AuthUser,
    State(state): State<AppState>,
    Query(params): Query<CursorParamsDto>,
) -> Result<Json<CambiosResponseDto>, ApiError> {
    tokio::task::spawn_blocking(move || {
        let desde = params.desde.unwrap_or(0);
        if desde < 0 {
            return Err(ApiError::validacion(
                "El cursor no puede ser negativo",
                "desde",
            ));
        }
        let limite = params.limite.unwrap_or(100).clamp(1, 100);

        let (eventos, nuevo_cursor, quedan_mas) =
            db::consultar_cambios_usuario(&state.pool, &claims.sub, desde, limite)?;

        Ok(Json(CambiosResponseDto {
            eventos,
            nuevo_cursor,
            quedan_mas,
        }))
    })
    .await
    .map_err(|_| ApiError::interno())?
}
