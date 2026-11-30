use axum::{
    extract::{rejection::JsonRejection, Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use chrono::{NaiveDate, Utc};

use crate::{
    auth::AuthUser,
    db::{self, GuardarGastoParams, IdempotenciaClaveDb},
    division,
    dtos::{GastoResponseDto, GrupoDetalleResponseDto, RegistrarGastoRequestDto},
    errores::ApiError,
    sincronizacion_helpers::{calcular_hash_sha256, extraer_idempotency_key},
    validaciones_grupos::{validar_participantes_gasto, verificar_suma_cero},
    AppState,
};

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route("/grupos/{id}", get(obtener_detalle_grupo))
        .route("/grupos/{id}/gastos", post(registrar_gasto))
}

async fn registrar_gasto(
    AuthUser(claims): AuthUser,
    Path(grupo_id): Path<String>,
    State(state): State<AppState>,
    headers: HeaderMap,
    entrada: Result<Json<RegistrarGastoRequestDto>, JsonRejection>,
) -> Result<(StatusCode, Json<GastoResponseDto>), ApiError> {
    db::verificar_miembro_activo(&state.pool, &grupo_id, &claims.sub)?;

    let Json(mut dto) = entrada
        .map_err(|_| ApiError::bad_request("Se requiere un JSON válido para registrar el gasto"))?;

    // Manejo de idempotencia criptográfica (ADR-16, RNF-17)
    let clave_idempotencia = extraer_idempotency_key(&headers);
    let request_bytes = serde_json::to_vec(&dto).unwrap_or_default();
    let request_hash = calcular_hash_sha256(&request_bytes);
    let ruta = format!("/grupos/{}/gastos", grupo_id);

    if let Some(ref clave) = clave_idempotencia {
        if let Some(registro_previo) =
            db::buscar_idempotencia_clave(&state.pool, clave, &claims.sub)?
        {
            if registro_previo.request_hash == request_hash {
                let gasto_cacheado: GastoResponseDto =
                    serde_json::from_str(&registro_previo.response_body)
                        .map_err(|_| ApiError::interno())?;
                return Ok((StatusCode::OK, Json(gasto_cacheado)));
            } else {
                return Err(ApiError::conflicto(
                    "Idempotency-Key ya fue utilizada con un cuerpo de solicitud diferente",
                ));
            }
        }
    }

    let concepto = dto.concepto.trim();
    if concepto.is_empty() || concepto.chars().count() > 255 {
        return Err(ApiError::validacion(
            "El concepto debe tener entre 1 y 255 caracteres",
            "concepto",
        ));
    }

    if dto.fecha.len() != 10
        || NaiveDate::parse_from_str(&dto.fecha, "%Y-%m-%d")
            .map(|fecha| fecha.format("%Y-%m-%d").to_string())
            .ok()
            .as_deref()
            != Some(dto.fecha.as_str())
    {
        return Err(ApiError::validacion(
            "La fecha debe usar YYYY-MM-DD",
            "fecha",
        ));
    }

    let ids: Vec<&str> = dto
        .participantes
        .iter()
        .map(|p| p.usuario_id.as_str())
        .collect();
    validar_participantes_gasto(&ids)
        .map_err(|mensaje| ApiError::validacion(&mensaje, "participantes"))?;

    comprobar_miembro(&state, &grupo_id, &dto.pagado_por, "pagado_por")?;

    for participante in &mut dto.participantes {
        comprobar_miembro(&state, &grupo_id, &participante.usuario_id, "participantes")?;

        // El motor usa el username para asignar los centavos sobrantes.
        // Tomamos ese dato de la base de datos.
        let usuario = db::buscar_por_id(&state.pool, &participante.usuario_id)
            .map_err(|_| ApiError::interno())?
            .ok_or_else(ApiError::interno)?;
        participante.username = usuario.username;
    }

    let cuotas = division::calcular_division(dto.monto, dto.regla, dto.participantes)
        .map_err(|mensaje| ApiError::bad_request(&mensaje))?;

    let gasto = db::insertar_gasto_con_divisiones(
        &state.pool,
        GuardarGastoParams {
            grupo_id: &grupo_id,
            concepto,
            monto: dto.monto,
            fecha: &dto.fecha,
            pagado_por: &dto.pagado_por,
            regla: dto.regla,
            cuotas: &cuotas,
        },
    )?;

    if let Some(ref clave) = clave_idempotencia {
        let ahora = Utc::now().to_rfc3339();
        let response_body = serde_json::to_string(&gasto).map_err(|_| ApiError::interno())?;
        let registro = IdempotenciaClaveDb {
            clave: clave.clone(),
            usuario_id: claims.sub.clone(),
            ruta,
            request_hash,
            response_status: StatusCode::CREATED.as_u16(),
            response_body,
            creado_en: ahora,
        };
        db::guardar_idempotencia_clave(&state.pool, &registro)?;
    }

    Ok((StatusCode::CREATED, Json(gasto)))
}

fn comprobar_miembro(
    state: &AppState,
    grupo_id: &str,
    usuario_id: &str,
    campo: &str,
) -> Result<(), ApiError> {
    db::verificar_miembro_activo(&state.pool, grupo_id, usuario_id)
        .map(|_| ())
        .map_err(|error| {
            if error.estado == StatusCode::NOT_FOUND {
                ApiError::validacion("El usuario debe ser miembro activo del grupo", campo)
            } else {
                error
            }
        })
}

async fn obtener_detalle_grupo(
    AuthUser(claims): AuthUser,
    Path(grupo_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<GrupoDetalleResponseDto>, ApiError> {
    db::verificar_miembro_activo(&state.pool, &grupo_id, &claims.sub)?;
    let detalle = db::obtener_detalle_grupo_con_balances(&state.pool, &grupo_id)?;

    let centavos = detalle
        .balances
        .iter()
        .map(|miembro| {
            let balance = miembro.balance.normalize();
            let escala = balance.scale();
            if escala > 2 {
                return Err(ApiError::interno());
            }

            let centavos = balance.mantissa() * 10_i128.pow(2 - escala);
            i64::try_from(centavos).map_err(|_| ApiError::interno())
        })
        .collect::<Result<Vec<_>, _>>()?;

    verificar_suma_cero(&centavos).map_err(|_| ApiError::interno())?;
    Ok(Json(detalle))
}
