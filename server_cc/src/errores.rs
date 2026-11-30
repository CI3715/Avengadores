use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};

use crate::dtos::ErrorRespuestaDto;

#[derive(Debug)]
pub struct ApiError {
    pub estado: StatusCode,
    pub cuerpo: ErrorRespuestaDto,
}

impl ApiError {
    pub fn nuevo(estado: StatusCode, codigo: &str, mensaje: &str, campo: Option<&str>) -> Self {
        Self {
            estado,
            cuerpo: ErrorRespuestaDto {
                codigo: codigo.to_owned(),
                mensaje: mensaje.to_owned(),
                campo: campo.map(str::to_owned),
            },
        }
    }

    pub fn validacion(mensaje: &str, campo: &str) -> Self {
        Self::nuevo(StatusCode::BAD_REQUEST, "VALIDACION", mensaje, Some(campo))
    }

    pub fn duplicado(campo: &str) -> Self {
        let mensaje = match campo {
            "correo" => "Ese correo ya está registrado.",
            "nombre_de_usuario" => "Ese nombre de usuario ya está en uso.",
            _ => "Ya existe un registro con ese valor.",
        };
        Self::nuevo(StatusCode::CONFLICT, "DUPLICADO", mensaje, Some(campo))
    }

    pub fn credenciales() -> Self {
        Self::nuevo(
            StatusCode::UNAUTHORIZED,
            "CREDENCIALES_INVALIDAS",
            "Correo o contraseña incorrectos.",
            None,
        )
    }

    pub fn no_autorizado() -> Self {
        Self::nuevo(
            StatusCode::UNAUTHORIZED,
            "NO_AUTORIZADO",
            "Se requiere un token válido y vigente.",
            None,
        )
    }

    pub fn interno() -> Self {
        Self::nuevo(
            StatusCode::INTERNAL_SERVER_ERROR,
            "ERROR_INTERNO",
            "No se pudo completar la solicitud.",
            None,
        )
    }

    pub fn no_encontrado(mensaje: &str) -> Self {
        Self::nuevo(StatusCode::NOT_FOUND, "NO_ENCONTRADO", mensaje, None)
    }

    pub fn prohibido(mensaje: &str) -> Self {
        Self::nuevo(StatusCode::FORBIDDEN, "PROHIBIDO", mensaje, None)
    }

    pub fn conflicto(mensaje: &str) -> Self {
        Self::nuevo(StatusCode::CONFLICT, "CONFLICTO", mensaje, None)
    }

    pub fn bad_request(mensaje: &str) -> Self {
        Self::nuevo(StatusCode::BAD_REQUEST, "SOLICITUD_INVALIDA", mensaje, None)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.estado, Json(self.cuerpo)).into_response()
    }
}
