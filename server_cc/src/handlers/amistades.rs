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
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    AppState,
    auth::AuthUser,
    db,
    dtos::{
        AmistadResponseDto, InvitarAmigoRequestDto, ListadoAmistadesResponseDto,
        RespuestaAmistadRequestDto,
    },
    errores::ApiError,
};

/// Enviar invitación de amistad (RF-SOC-05, INV-10).
///
/// Crea una solicitud de amistad en estado `PENDIENTE`.
pub async fn invitar_amigo(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<InvitarAmigoRequestDto>,
) -> Result<(StatusCode, Json<AmistadResponseDto>), ApiError> {
    // Identificador del usuario que emite la solicitud (obtenido del token JWT verificado)
    let emisor_id = &auth.0.sub;
    // Identificador del usuario destinatario de la invitación
    let receptor_id = &payload.usuario_id;

    // Validación 1: Impedir auto-invitaciones
    if emisor_id == receptor_id {
        return Err(ApiError::bad_request(
            "No puedes enviarte una invitación a ti mismo",
        ));
    }

    // Validación 2: Verificar que el receptor exista en la base de datos (Entrega 6 §2.6)
    let receptor_existe = db::buscar_por_id(&state.pool, receptor_id)
        .map_err(|_| ApiError::interno())?
        .is_some();

    if !receptor_existe {
        return Err(ApiError::no_encontrado("Usuario no encontrado"));
    }

    // Validación 3: Consultar si existe un vínculo previo activo o solicitud pendiente
    // en cualquiera de los dos sentidos (bilateralidad de la relación)
    if let Some((_id, estado)) = db::consultar_estado_amistad(&state.pool, emisor_id, receptor_id)? {
        if estado == "ACEPTADA" {
            return Err(ApiError::conflicto("Ya son amigos"));
        }
        if estado == "PENDIENTE" {
            return Err(ApiError::conflicto(
                "Ya existe una invitación pendiente",
            ));
        }
    }

    // Persistir la nueva solicitud de amistad en estado inicial 'PENDIENTE'
    let amistad = db::crear_invitacion_amistad(&state.pool, emisor_id, receptor_id)?;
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
    // Obtener la invitación desde la base de datos
    let invitacion = db::obtener_amistad_por_id(&state.pool, &id)?
        .ok_or_else(|| ApiError::no_encontrado("Invitación no encontrada"))?;

    // Verificación de autorización: únicamente el receptor puede aceptar o rechazar
    if invitacion.usuario_receptor_id != auth.0.sub {
        return Err(ApiError::prohibido(
            "Solo el destinatario puede responder esta invitación",
        ));
    }

    // Verificación de estado: rechazar doble respuesta si no se encuentra 'PENDIENTE'
    if invitacion.estado != "PENDIENTE" {
        return Err(ApiError::conflicto(
            "La invitación ya fue respondida anteriormente",
        ));
    }

    // Actualizar el estado en la base de datos según la decisión del destinatario
    let actualizada = db::responder_invitacion_amistad(&state.pool, &id, payload.aceptar)?;
    Ok(Json(actualizada))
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
    // Consultar el grafo de amistades del usuario autenticado
    let listado = db::listar_amistades_usuario(&state.pool, &auth.0.sub)?;
    Ok(Json(listado))
}

/// Eliminar bilateralmente una relación de amistad existente (RF-SOC-06).
/// Disuelve el vínculo de amistad entre dos personas.
/// Generada mediante IA pi del laboratorio para la Entrega 6
 pub async fn eliminar_amistad(
     auth: AuthUser,
     Path(id): Path<String>,
     State(state): State<AppState>
 ) -> Result<StatusCode, ApiError> {
     // 1. Buscar la invitación/amistad en la base de datos
     let invitation = db::obtener_amistad_por_id(&state.pool, &id)?
         .ok_or(ApiError::no_encontrado("Amistad no encontrada"))?;

     // 2. Verificar que el usuario autenticado sea el emisor o receptor
     if auth.0.sub != invitation.usuario_emisor_id && auth.0.sub != invitation.usuario_receptor_id {
         return Err(ApiError::prohibido("No perteneces a esta relación de amistad"));
     }

     // 3. Eliminar la amistad física si pertenece
     db::eliminar_amistad_fisica(&state.pool, &id)?;

     Ok(StatusCode::NO_CONTENT)
 }