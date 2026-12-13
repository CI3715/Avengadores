use axum::{
    extract::{rejection::JsonRejection, Query, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    auth::{hashear_password, AuthUser},
    db::{self, UsuarioDb},
    dtos::{
        BuscarUsuarioQueryDto, RegistroRequestDto, UsuarioPerfilPublicoDto, UsuarioRespuestaDto,
    },
    errores::ApiError,
    validaciones::validar_registro,
    AppState,
};

pub async fn registrar_usuario(
    State(state): State<AppState>,
    entrada: Result<Json<RegistroRequestDto>, JsonRejection>,
) -> Result<(StatusCode, Json<UsuarioRespuestaDto>), ApiError> {
    tokio::task::spawn_blocking(move || {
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
        let password_hash = hashear_password(&contrasena).map_err(|_| ApiError::interno())?;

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
    })
    .await
    .map_err(|_| ApiError::interno())?
}

pub async fn obtener_perfil(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> Result<Json<UsuarioRespuestaDto>, ApiError> {
    tokio::task::spawn_blocking(move || {
        let usuario = db::buscar_por_id(&state.pool, &claims.sub)
            .map_err(|_| ApiError::interno())?
            .ok_or_else(ApiError::no_autorizado)?;

        Ok(Json(usuario.into()))
    })
    .await
    .map_err(|_| ApiError::interno())?
}

/// Búsqueda exacta de usuario por nombre de usuario (Directorio Seguro - RF-SOC-04).
///
/// Permite localizar usuarios para iniciar solicitudes de amistad respetando
/// los siguientes principios de seguridad y privacidad:
/// 1. Coincidencia exacta: no se permiten búsquedas por prefijo, subcadenas ni
///    autocompletado para mitigar la recolección masiva o enumeración de cuentas.
/// 2. Privacidad de datos: devuelve exclusivamente `UsuarioPerfilPublicoDto`
///    (`id`, `username`, `nombre_visible`). El correo electrónico (`email`)
///    y los hashes criptográficos nunca viajan en la respuesta.
/// 3. Validación de entrada: rechaza con `400 Bad Request` si el parámetro
///    `usuario` está vacío o compuesto únicamente por espacios en blanco.
/// 4. Autorización estricta (`RNF-07`): exige un token de sesión JWT válido (`AuthUser`).
pub async fn buscar_usuario_exacto(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(params): Query<BuscarUsuarioQueryDto>,
) -> Result<Json<UsuarioPerfilPublicoDto>, ApiError> {
    tokio::task::spawn_blocking(move || {
        // Normalizar y sanear la entrada eliminando espacios en blanco perimetrales
        let query_username = params.usuario.trim();
        if query_username.is_empty() || query_username.len() > 30 {
            return Err(ApiError::bad_request(
                "El usuario debe contener entre 1 y 30 caracteres",
            ));
        }

        // Consultar el catálogo de usuarios por coincidencia exacta insensible/sensible a mayúsculas
        match db::buscar_perfil_publico_por_username(&state.pool, query_username)? {
            Some(usuario) => {
                // Retornar únicamente los datos públicos permitidos por RF-SOC-04
                Ok(Json(UsuarioPerfilPublicoDto {
                    id: usuario.id,
                    username: usuario.username,
                    nombre_visible: usuario.nombre_visible,
                }))
            }
            None => {
                // Respuesta uniforme 404 para proteger la existencia de usuarios ante barridos
                Err(ApiError::no_encontrado("Usuario no encontrado"))
            }
        }
    })
    .await
    .map_err(|_| ApiError::interno())?
}
