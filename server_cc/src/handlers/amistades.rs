//! Controladores de Ciclo de Vida de Amistades
//!
//! Este módulo gestiona las relaciones sociales bilaterales entre usuarios autenticados:
//! - RF-SOC-05 / INV-10: Envío de invitaciones de amistad y validación de precondiciones
//!   (prevención de auto-invitaciones, solicitudes duplicadas e invitaciones a amigos actuales).
//! - RF-SOC-05: Aceptación o rechazo con respuesta exclusiva del destinatario legítimo,
//!   garantizando la inmutabilidad de la decisión (no admite doble respuesta).
//! - RF-SOC-05: Listado estructurado de amigos activos e invitaciones pendientes (enviadas y recibidas).
//! - RF-SOC-06: Disolución bilateral de amistad sin efectos colaterales en la integridad
//!   histórica de grupos compartidos ni balances preexistentes.
//! - RNF-07: Verificación estricta de autorización mediante token JWT (`AuthUser`).

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::{
    auth::AuthUser,
    db,
    dtos::{
        AmistadResponseDto, InvitarAmigoRequestDto, ListadoAmistadesResponseDto,
        RespuestaAmistadRequestDto,
    },
    errores::ApiError,
    AppState,
};

/// Enviar invitación de amistad (RF-SOC-05, INV-10).
///
/// Crea una solicitud de amistad en estado `PENDIENTE`.
pub async fn invitar_amigo(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<InvitarAmigoRequestDto>,
) -> Result<(StatusCode, Json<AmistadResponseDto>), ApiError> {
    let pool = state.pool.clone();
    let emisor_id = auth.0.sub;
    let receptor_id = payload.usuario_id;

    let amistad = tokio::task::spawn_blocking(move || {
        db::crear_invitacion_amistad(&pool, &emisor_id, &receptor_id)
    })
    .await
    .map_err(|_| ApiError::interno())??;

    Ok((StatusCode::CREATED, Json(amistad)))
}

/// Responder a una invitación de amistad recibida (RF-SOC-05, INV-10).
///
/// Permite al destinatario aceptar (`ACEPTADA`) o rechazar (`RECHAZADA`) una solicitud.
pub async fn responder_invitacion(
    auth: AuthUser,
    Path(id): Path<String>,
    State(state): State<AppState>,
    Json(payload): Json<RespuestaAmistadRequestDto>,
) -> Result<Json<AmistadResponseDto>, ApiError> {
    let pool = state.pool.clone();
    let receptor_id = auth.0.sub;

    let amistad = tokio::task::spawn_blocking(move || {
        db::responder_amistad_autorizada(&pool, &id, payload.aceptar, &receptor_id)
    })
    .await
    .map_err(|_| ApiError::interno())??;

    Ok(Json(amistad))
}

/// Listar amigos confirmados e invitaciones pendientes del usuario autenticado (RF-SOC-05).
///
/// Devuelve un objeto estructurado que contiene:
/// - `amigos`: Lista de usuarios con amistad mutua confirmada (`ACEPTADA`).
/// - `invitaciones_recibidas`: Solicitudes pendientes dirigidas al usuario autenticado.
/// - `invitaciones_enviadas`: Solicitudes pendientes emitidas por el usuario autenticado.
pub async fn listar_amistades(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<ListadoAmistadesResponseDto>, ApiError> {
    tokio::task::spawn_blocking(move || {
        // Consultar el grafo de amistades del usuario autenticado
        let listado = db::listar_amistades_usuario(&state.pool, &auth.0.sub)?;
        Ok(Json(listado))
    })
    .await
    .map_err(|_| ApiError::interno())?
}

/// Eliminar bilateralmente una relación de amistad existente (RF-SOC-06).
/// Disuelve el vínculo de amistad entre dos personas.
/// Generada mediante IA pi del laboratorio para la Entrega 6
pub async fn eliminar_amistad(
    auth: AuthUser,
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Result<StatusCode, ApiError> {
    tokio::task::spawn_blocking(move || {
        // 1. Buscar la invitación/amistad en la base de datos
        let invitation = db::obtener_amistad_por_id(&state.pool, &id)?
            .ok_or(ApiError::no_encontrado("Amistad no encontrada"))?;

        // 2. Verificar que el usuario autenticado sea el emisor o receptor
        if auth.0.sub != invitation.usuario_emisor_id
            && auth.0.sub != invitation.usuario_receptor_id
        {
            return Err(ApiError::prohibido(
                "No perteneces a esta relación de amistad",
            ));
        }

        // 3. Eliminar la amistad física si pertenece
        db::eliminar_amistad_fisica(&state.pool, &id)?;

        Ok(StatusCode::NO_CONTENT)
    })
    .await
    .map_err(|_| ApiError::interno())?
}
