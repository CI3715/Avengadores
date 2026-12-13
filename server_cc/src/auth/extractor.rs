use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};

use super::jwt::{validar_token, Claims};
use crate::{errores::ApiError, AppState};

#[derive(Debug, Clone)]
pub struct AuthUser(pub Claims);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let encabezado = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|valor| valor.to_str().ok())
            .ok_or_else(ApiError::no_autorizado)?;

        let (esquema, token) = encabezado
            .split_once(' ')
            .ok_or_else(ApiError::no_autorizado)?;

        if !esquema.eq_ignore_ascii_case("Bearer")
            || token.is_empty()
            || token.chars().any(char::is_whitespace)
        {
            return Err(ApiError::no_autorizado());
        }

        let claims = validar_token(token, &state.config.jwt_secret)
            .map_err(|_| ApiError::no_autorizado())?;

        let pool = state.pool.clone();
        let usuario_id = claims.sub.clone();
        let existe = tokio::task::spawn_blocking(move || {
            let conn = pool.lock().map_err(|_| ApiError::interno())?;
            conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM usuarios WHERE id = ?1)",
                [usuario_id],
                |fila| fila.get::<_, bool>(0),
            )
            .map_err(|_| ApiError::interno())
        })
        .await
        .map_err(|_| ApiError::interno())??;

        if !existe {
            return Err(ApiError::no_autorizado());
        }

        Ok(AuthUser(claims))
    }
}
