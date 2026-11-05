use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts, StatusCode},
};

use super::jwt::{validar_token, Claims};
use crate::AppState;

/// Extractor tipado para Axum que valida el token Bearer en el encabezado `Authorization`.
///
/// Requerimiento RF-SOC-02, RF-SOC-03:
/// Exige la cabecera `Authorization: Bearer <token>`. Si el token está ausente,
/// tiene formato incorrecto, ha sido alterado o ha superado su fecha de expiración,
/// rechaza inmediatamente la petición HTTP con código `401 Unauthorized` antes
/// de que el controlador sea invocado.
#[derive(Debug, Clone)]
pub struct AuthUser(pub Claims);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or(StatusCode::UNAUTHORIZED)?;

        let claims = validar_token(token, &state.config.jwt_secret)
            .map_err(|_| StatusCode::UNAUTHORIZED)?;

        Ok(AuthUser(claims))
    }
}
