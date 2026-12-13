use axum::{
    extract::{rejection::JsonRejection, Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};

use crate::{
    auth::AuthUser,
    db::{self, RolMiembro},
    dtos::{
        CrearGrupoRequestDto, GrupoResponseDto, InvitarMiembroGrupoRequestDto,
        ListadoMisGruposResponseDto, MiembroGrupoResponseDto, RespuestaInvitacionGrupoRequestDto,
    },
    errores::ApiError,
    validaciones_grupos::{validar_actividad_grupo, validar_moneda_grupo, validar_nombre_grupo},
    AppState,
};

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route("/grupos", get(listar_grupos).post(crear_grupo))
        .route("/grupos/{id}/miembros", post(invitar_miembro_grupo))
        .route(
            "/grupos/{id}/miembros/yo/respuesta",
            post(responder_invitacion_grupo),
        )
}

async fn crear_grupo(
    AuthUser(claims): AuthUser,
    State(state): State<AppState>,
    entrada: Result<Json<CrearGrupoRequestDto>, JsonRejection>,
) -> Result<(StatusCode, Json<GrupoResponseDto>), ApiError> {
    tokio::task::spawn_blocking(move || {
        let Json(dto) = entrada
            .map_err(|_| ApiError::bad_request("Se requiere un JSON válido para crear el grupo"))?;

        let nombre = validar_nombre_grupo(&dto.nombre)
            .map_err(|mensaje| ApiError::validacion(&mensaje, "nombre"))?;
        let moneda = validar_moneda_grupo(&dto.moneda)
            .map_err(|mensaje| ApiError::validacion(&mensaje, "moneda"))?;
        if dto
            .descripcion
            .as_deref()
            .is_some_and(|texto| texto.chars().count() > 500)
        {
            return Err(ApiError::validacion(
                "La descripción admite hasta 500 caracteres",
                "descripcion",
            ));
        }
        let actividad = validar_actividad_grupo(dto.actividad.as_deref())
            .map_err(|mensaje| ApiError::validacion(&mensaje, "actividad"))?;

        let grupo = db::crear_grupo_con_precision(
            &state.pool,
            &nombre,
            dto.descripcion.as_deref(),
            &moneda,
            actividad.as_deref(),
            &claims.sub,
            dto.decimales.unwrap_or(2),
        )?;

        Ok((StatusCode::CREATED, Json(grupo)))
    })
    .await
    .map_err(|_| ApiError::interno())?
}

async fn listar_grupos(
    AuthUser(claims): AuthUser,
    State(state): State<AppState>,
) -> Result<Json<ListadoMisGruposResponseDto>, ApiError> {
    tokio::task::spawn_blocking(move || {
        let grupos = db::listar_grupos_usuario(&state.pool, &claims.sub)?;
        Ok(Json(grupos))
    })
    .await
    .map_err(|_| ApiError::interno())?
}

async fn invitar_miembro_grupo(
    AuthUser(claims): AuthUser,
    Path(grupo_id): Path<String>,
    State(state): State<AppState>,
    entrada: Result<Json<InvitarMiembroGrupoRequestDto>, JsonRejection>,
) -> Result<(StatusCode, Json<MiembroGrupoResponseDto>), ApiError> {
    tokio::task::spawn_blocking(move || {
        let rol = db::verificar_miembro_activo(&state.pool, &grupo_id, &claims.sub)?;

        if !matches!(rol, RolMiembro::Admin) {
            return Err(ApiError::prohibido(
                "Solo el administrador puede invitar miembros",
            ));
        }

        let Json(dto) = entrada.map_err(|_| {
            ApiError::bad_request("Se requiere un JSON con el usuario_id del invitado")
        })?;

        if dto.usuario_id.trim().is_empty() {
            return Err(ApiError::validacion(
                "El usuario invitado es obligatorio",
                "usuario_id",
            ));
        }

        if db::buscar_por_id(&state.pool, &dto.usuario_id)
            .map_err(|_| ApiError::interno())?
            .is_none()
        {
            return Err(ApiError::no_encontrado("Usuario no encontrado"));
        }
        if !db::son_amigos_confirmados(&state.pool, &claims.sub, &dto.usuario_id)? {
            return Err(ApiError::prohibido(
                "Solo puedes invitar a amigos confirmados",
            ));
        }

        let invitacion = db::invitar_miembro_a_grupo(&state.pool, &grupo_id, &dto.usuario_id)?;
        Ok((StatusCode::CREATED, Json(invitacion)))
    })
    .await
    .map_err(|_| ApiError::interno())?
}

async fn responder_invitacion_grupo(
    AuthUser(claims): AuthUser,
    Path(grupo_id): Path<String>,
    State(state): State<AppState>,
    entrada: Result<Json<RespuestaInvitacionGrupoRequestDto>, JsonRejection>,
) -> Result<Json<MiembroGrupoResponseDto>, ApiError> {
    tokio::task::spawn_blocking(move || {
        let Json(dto) = entrada.map_err(|_| {
            ApiError::bad_request("Se requiere un JSON con el campo aceptar de tipo booleano")
        })?;

        let miembro =
            db::responder_invitacion_grupo(&state.pool, &grupo_id, &claims.sub, dto.aceptar)?;

        Ok(Json(miembro))
    })
    .await
    .map_err(|_| ApiError::interno())?
}
