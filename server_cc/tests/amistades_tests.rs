//! Pruebas de Integración para Directorio Seguro y Amistades (Entrega 6)
//!
//! Requerimientos cubiertos:
//! - RF-SOC-04: Búsqueda exacta de usuarios (privacidad, sin correo, coincidencia exacta).
//! - RF-SOC-05 / INV-10: Ciclo de invitaciones de amistad (anti-duplicados, anti-autoinvitación,
//!   respuesta exclusiva del destinatario, inmutabilidad tras respuesta).
//! - RF-SOC-06: Eliminación bilateral de amistad (204 No Content, no afecta grupos ni terceros).
//! - RNF-07: Autorización estricta por token JWT.

use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use serde_json::{json, Value};
use tower::ServiceExt;

use server_cc::{
    auth::generar_token,
    config::Config,
    db::{self, inicializar_db, DbPool, UsuarioDb},
    router, AppState,
};

fn preparar() -> (Router, AppState) {
    let state = AppState {
        pool: inicializar_db(":memory:").expect("DB SQLite en memoria inicializada"),
        config: Config {
            server_host: "127.0.0.1".into(),
            server_port: 0,
            database_url: ":memory:".into(),
            jwt_secret: "secreto-jwt-amistades-test".into(),
            jwt_expiracion_minutos: 60,
        },
    };
    (router(state.clone()), state)
}

fn crear_usuario(pool: &DbPool, id: &str, username: &str, correo: &str, nombre: &str) -> UsuarioDb {
    let usuario = UsuarioDb {
        id: id.to_string(),
        username: username.to_string(),
        nombre_visible: nombre.to_string(),
        correo_normalizado: correo.to_lowercase(),
        correo_original: correo.to_string(),
        password_hash: "hash_demo_amistades".to_string(),
        creado_en: "2026-11-11T00:00:00Z".to_string(),
    };
    db::insertar_usuario(pool, &usuario).expect("Usuario insertado en BD");
    usuario
}

fn token_para(usuario: &UsuarioDb, state: &AppState) -> String {
    generar_token(
        &usuario.id,
        &usuario.username,
        &state.config.jwt_secret,
        state.config.jwt_expiracion_minutos,
    )
    .expect("Token generado")
    .0
}

async fn solicitar(
    app: &Router,
    metodo: &str,
    ruta: &str,
    datos: Option<Value>,
    token: Option<&str>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(metodo).uri(ruta);

    if let Some(tok) = token {
        builder = builder.header("authorization", format!("Bearer {tok}"));
    }

    let body = match datos {
        Some(datos) => {
            builder = builder.header("content-type", "application/json");
            Body::from(datos.to_string())
        }
        None => Body::empty(),
    };

    let respuesta = app
        .clone()
        .oneshot(builder.body(body).expect("Request válido"))
        .await
        .expect("Respuesta recibida");

    let estado = respuesta.status();
    let bytes = to_bytes(respuesta.into_body(), 1024 * 1024)
        .await
        .expect("Lectura de bytes del body");

    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).expect("Respuesta JSON válida")
    };

    (estado, json)
}

// =========================================================================
// 1. Pruebas de Directorio Seguro (RF-SOC-04, RNF-07)
// =========================================================================

#[tokio::test]
async fn test_buscar_usuario_requiere_autenticacion() {
    let (app, _) = preparar();
    let (estado, _) = solicitar(&app, "GET", "/usuarios?usuario=beto", None, None).await;
    assert_eq!(estado, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_buscar_usuario_parametro_vacio_o_espacios() {
    let (app, state) = preparar();
    let ana = crear_usuario(&state.pool, "u_ana", "ana", "ana@usb.ve", "Ana García");
    let token_ana = token_para(&ana, &state);

    // Parámetro vacío
    let (estado1, json1) =
        solicitar(&app, "GET", "/usuarios?usuario=", None, Some(&token_ana)).await;
    assert_eq!(estado1, StatusCode::BAD_REQUEST);
    assert_eq!(json1["codigo"], "SOLICITUD_INVALIDA");

    // Parámetro con solo espacios
    let (estado2, json2) = solicitar(
        &app,
        "GET",
        "/usuarios?usuario=%20%20",
        None,
        Some(&token_ana),
    )
    .await;
    assert_eq!(estado2, StatusCode::BAD_REQUEST);
    assert_eq!(json2["codigo"], "SOLICITUD_INVALIDA");
}

#[tokio::test]
async fn test_buscar_usuario_no_encontrado() {
    let (app, state) = preparar();
    let ana = crear_usuario(&state.pool, "u_ana", "ana", "ana@usb.ve", "Ana García");
    let token_ana = token_para(&ana, &state);

    let (estado, json) = solicitar(
        &app,
        "GET",
        "/usuarios?usuario=fantasma",
        None,
        Some(&token_ana),
    )
    .await;
    assert_eq!(estado, StatusCode::NOT_FOUND);
    assert_eq!(json["codigo"], "NO_ENCONTRADO");
}

#[tokio::test]
async fn test_buscar_usuario_exacto_exito_y_privacidad_estricta() {
    let (app, state) = preparar();
    let ana = crear_usuario(&state.pool, "u_ana", "ana", "ana@usb.ve", "Ana García");
    let beto = crear_usuario(
        &state.pool,
        "u_beto",
        "beto",
        "beto.privado@usb.ve",
        "Alberto Gómez",
    );

    let token_ana = token_para(&ana, &state);

    let (estado, json) = solicitar(
        &app,
        "GET",
        "/usuarios?usuario=beto",
        None,
        Some(&token_ana),
    )
    .await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(json["id"], beto.id);
    assert_eq!(json["username"], "beto");
    assert_eq!(json["nombre_visible"], "Alberto Gómez");

    // VERIFICACIÓN ESTRICTA DE PRIVACIDAD: Nunca exponer correo ni contraseñas
    assert!(json.get("correo").is_none());
    assert!(json.get("email").is_none());
    assert!(json.get("correo_normalizado").is_none());
    assert!(json.get("correo_original").is_none());
    assert!(json.get("password_hash").is_none());
    assert!(json.get("contrasena").is_none());
}

// =========================================================================
// 2. Pruebas de Invitaciones y Ciclo de Amistades (RF-SOC-05, INV-10)
// =========================================================================

#[tokio::test]
async fn test_invitar_amigo_auto_invitacion_rechazada() {
    let (app, state) = preparar();
    let ana = crear_usuario(&state.pool, "u_ana", "ana", "ana@usb.ve", "Ana García");
    let token_ana = token_para(&ana, &state);

    let (estado, json) = solicitar(
        &app,
        "POST",
        "/amistades",
        Some(json!({ "usuario_id": ana.id })),
        Some(&token_ana),
    )
    .await;

    assert_eq!(estado, StatusCode::BAD_REQUEST);
    assert_eq!(json["codigo"], "SOLICITUD_INVALIDA");
    assert_eq!(
        json["mensaje"],
        "No puedes enviarte una invitación a ti mismo"
    );
}

#[tokio::test]
async fn test_invitar_amigo_receptor_inexistente_retorna_404() {
    let (app, state) = preparar();
    let ana = crear_usuario(&state.pool, "u_ana", "ana", "ana@usb.ve", "Ana García");
    let token_ana = token_para(&ana, &state);

    let (estado, json) = solicitar(
        &app,
        "POST",
        "/amistades",
        Some(json!({ "usuario_id": "usuario_fantasma_inexistente" })),
        Some(&token_ana),
    )
    .await;

    assert_eq!(estado, StatusCode::NOT_FOUND);
    assert_eq!(json["codigo"], "NO_ENCONTRADO");
    assert_eq!(json["mensaje"], "Usuario no encontrado");
}

#[tokio::test]
async fn test_invitar_amigo_exito_y_duplicados_cruzados_409() {
    let (app, state) = preparar();
    let ana = crear_usuario(&state.pool, "u_ana", "ana", "ana@usb.ve", "Ana García");
    let beto = crear_usuario(
        &state.pool,
        "u_beto",
        "beto",
        "beto@usb.ve",
        "Alberto Gómez",
    );

    let token_ana = token_para(&ana, &state);
    let token_beto = token_para(&beto, &state);

    // 1. Ana invita a Beto -> 201 Created
    let (estado1, json1) = solicitar(
        &app,
        "POST",
        "/amistades",
        Some(json!({ "usuario_id": beto.id })),
        Some(&token_ana),
    )
    .await;
    assert_eq!(estado1, StatusCode::CREATED);
    assert_eq!(json1["usuario_emisor_id"], ana.id);
    assert_eq!(json1["usuario_receptor_id"], beto.id);
    assert_eq!(json1["estado"], "PENDIENTE");

    // 2. Ana intenta invitar a Beto de nuevo mientras está pendiente -> 409 Conflicto
    let (estado2, json2) = solicitar(
        &app,
        "POST",
        "/amistades",
        Some(json!({ "usuario_id": beto.id })),
        Some(&token_ana),
    )
    .await;
    assert_eq!(estado2, StatusCode::CONFLICT);
    assert_eq!(json2["codigo"], "CONFLICTO");
    assert_eq!(json2["mensaje"], "Ya existe una invitación pendiente");

    // 3. Beto intenta invitar a Ana mientras hay solicitud cruzada pendiente -> 409 Conflicto
    let (estado3, json3) = solicitar(
        &app,
        "POST",
        "/amistades",
        Some(json!({ "usuario_id": ana.id })),
        Some(&token_beto),
    )
    .await;
    assert_eq!(estado3, StatusCode::CONFLICT);
    assert_eq!(json3["codigo"], "CONFLICTO");
    assert_eq!(json3["mensaje"], "Ya existe una invitación pendiente");
}

#[tokio::test]
async fn test_responder_invitacion_permisos_y_doble_respuesta() {
    let (app, state) = preparar();
    let ana = crear_usuario(&state.pool, "u_ana", "ana", "ana@usb.ve", "Ana García");
    let beto = crear_usuario(
        &state.pool,
        "u_beto",
        "beto",
        "beto@usb.ve",
        "Alberto Gómez",
    );
    let carla = crear_usuario(
        &state.pool,
        "u_carla",
        "carla",
        "carla@usb.ve",
        "Carla Soto",
    );

    let token_ana = token_para(&ana, &state);
    let token_beto = token_para(&beto, &state);
    let token_carla = token_para(&carla, &state);

    // Ana invita a Beto
    let (_, json_creacion) = solicitar(
        &app,
        "POST",
        "/amistades",
        Some(json!({ "usuario_id": beto.id })),
        Some(&token_ana),
    )
    .await;
    let amistad_id = json_creacion["id"].as_str().unwrap();

    // 1. Invitación no encontrada -> 404
    let (estado_404, _) = solicitar(
        &app,
        "POST",
        "/amistades/id_fantasma/respuesta",
        Some(json!({ "aceptar": true })),
        Some(&token_beto),
    )
    .await;
    assert_eq!(estado_404, StatusCode::NOT_FOUND);

    // 2. Ana (emisora) intenta responder su propia invitación -> 403 Forbidden
    let (estado_emisor, json_emisor) = solicitar(
        &app,
        "POST",
        &format!("/amistades/{amistad_id}/respuesta"),
        Some(json!({ "aceptar": true })),
        Some(&token_ana),
    )
    .await;
    assert_eq!(estado_emisor, StatusCode::FORBIDDEN);
    assert_eq!(json_emisor["codigo"], "PROHIBIDO");

    // 3. Carla (tercera ajena) intenta responder la invitación de Beto -> 403 Forbidden
    let (estado_carla, json_carla) = solicitar(
        &app,
        "POST",
        &format!("/amistades/{amistad_id}/respuesta"),
        Some(json!({ "aceptar": true })),
        Some(&token_carla),
    )
    .await;
    assert_eq!(estado_carla, StatusCode::FORBIDDEN);
    assert_eq!(json_carla["codigo"], "PROHIBIDO");

    // 4. Beto (destinatario legítimo) acepta la invitación -> 200 OK
    let (estado_ok, json_ok) = solicitar(
        &app,
        "POST",
        &format!("/amistades/{amistad_id}/respuesta"),
        Some(json!({ "aceptar": true })),
        Some(&token_beto),
    )
    .await;
    assert_eq!(estado_ok, StatusCode::OK);
    assert_eq!(json_ok["estado"], "ACEPTADA");

    // 5. Doble respuesta: intentar responder de nuevo una invitación ya respondida -> 409 Conflict
    let (estado_doble, json_doble) = solicitar(
        &app,
        "POST",
        &format!("/amistades/{amistad_id}/respuesta"),
        Some(json!({ "aceptar": true })),
        Some(&token_beto),
    )
    .await;
    assert_eq!(estado_doble, StatusCode::CONFLICT);
    assert_eq!(json_doble["codigo"], "CONFLICTO");
    assert_eq!(
        json_doble["mensaje"],
        "La invitación ya fue respondida anteriormente"
    );

    // 6. Intentar invitar a quien ya es amigo formalmente (INV-10) -> 409 Conflict
    let (estado_ya_amigos, json_ya_amigos) = solicitar(
        &app,
        "POST",
        "/amistades",
        Some(json!({ "usuario_id": beto.id })),
        Some(&token_ana),
    )
    .await;
    assert_eq!(estado_ya_amigos, StatusCode::CONFLICT);
    assert_eq!(json_ya_amigos["mensaje"], "Ya son amigos");
}

#[tokio::test]
async fn test_listar_amistades_e_invitaciones() {
    let (app, state) = preparar();
    let ana = crear_usuario(&state.pool, "u_ana", "ana", "ana@usb.ve", "Ana García");
    let beto = crear_usuario(
        &state.pool,
        "u_beto",
        "beto",
        "beto@usb.ve",
        "Alberto Gómez",
    );
    let carla = crear_usuario(
        &state.pool,
        "u_carla",
        "carla",
        "carla@usb.ve",
        "Carla Soto",
    );

    let token_ana = token_para(&ana, &state);
    let token_beto = token_para(&beto, &state);
    let token_carla = token_para(&carla, &state);

    // Ana invita a Beto y Beto acepta
    let (_, inv_beto) = solicitar(
        &app,
        "POST",
        "/amistades",
        Some(json!({ "usuario_id": beto.id })),
        Some(&token_ana),
    )
    .await;
    let inv_beto_id = inv_beto["id"].as_str().unwrap();
    solicitar(
        &app,
        "POST",
        &format!("/amistades/{inv_beto_id}/respuesta"),
        Some(json!({ "aceptar": true })),
        Some(&token_beto),
    )
    .await;

    // Carla invita a Ana (pendiente)
    solicitar(
        &app,
        "POST",
        "/amistades",
        Some(json!({ "usuario_id": ana.id })),
        Some(&token_carla),
    )
    .await;

    // Consultar amistades de Ana
    let (estado, json) = solicitar(&app, "GET", "/amistades", None, Some(&token_ana)).await;
    assert_eq!(estado, StatusCode::OK);

    // Amigos confirmados: Beto
    let amigos = json["amigos"].as_array().unwrap();
    assert_eq!(amigos.len(), 1);
    assert_eq!(amigos[0]["username"], "beto");

    // Invitaciones recibidas: de Carla
    let recibidas = json["invitaciones_recibidas"].as_array().unwrap();
    assert_eq!(recibidas.len(), 1);
    assert_eq!(recibidas[0]["username"], "carla");

    // Invitaciones enviadas: ninguna pendiente
    let enviadas = json["invitaciones_enviadas"].as_array().unwrap();
    assert_eq!(enviadas.len(), 0);
}

// =========================================================================
// 3. Pruebas de Eliminación Bilateral de Amistad (RF-SOC-06)
// =========================================================================

#[tokio::test]
async fn test_eliminar_amistad_bilateral_y_permisos() {
    let (app, state) = preparar();
    let ana = crear_usuario(&state.pool, "u_ana", "ana", "ana@usb.ve", "Ana García");
    let beto = crear_usuario(
        &state.pool,
        "u_beto",
        "beto",
        "beto@usb.ve",
        "Alberto Gómez",
    );
    let daniel = crear_usuario(
        &state.pool,
        "u_daniel",
        "daniel",
        "daniel@usb.ve",
        "Daniel Mora",
    );

    let token_ana = token_para(&ana, &state);
    let token_beto = token_para(&beto, &state);
    let token_daniel = token_para(&daniel, &state);

    // Ana invita a Beto y Beto acepta
    let (_, inv) = solicitar(
        &app,
        "POST",
        "/amistades",
        Some(json!({ "usuario_id": beto.id })),
        Some(&token_ana),
    )
    .await;
    let amistad_id = inv["id"].as_str().unwrap();
    solicitar(
        &app,
        "POST",
        &format!("/amistades/{amistad_id}/respuesta"),
        Some(json!({ "aceptar": true })),
        Some(&token_beto),
    )
    .await;

    // 1. Intento de borrado por Daniel (usuario ajeno a la relación) -> 403 Forbidden
    let (estado_ajeno, json_ajeno) = solicitar(
        &app,
        "DELETE",
        &format!("/amistades/{amistad_id}"),
        None,
        Some(&token_daniel),
    )
    .await;
    assert_eq!(estado_ajeno, StatusCode::FORBIDDEN);
    assert_eq!(json_ajeno["codigo"], "PROHIBIDO");

    // 2. Beto (receptor) elimina la amistad bilateralmente -> 204 No Content
    let (estado_borrado, json_borrado) = solicitar(
        &app,
        "DELETE",
        &format!("/amistades/{amistad_id}"),
        None,
        Some(&token_beto),
    )
    .await;
    assert_eq!(estado_borrado, StatusCode::NO_CONTENT);
    assert_eq!(json_borrado, Value::Null);

    // 3. Verificar que ya no son amigos en el listado
    let (_, listado) = solicitar(&app, "GET", "/amistades", None, Some(&token_ana)).await;
    assert_eq!(listado["amigos"].as_array().unwrap().len(), 0);

    // 4. Intentar borrar nuevamente -> 404 Not Found
    let (estado_404, _) = solicitar(
        &app,
        "DELETE",
        &format!("/amistades/{amistad_id}"),
        None,
        Some(&token_ana),
    )
    .await;
    assert_eq!(estado_404, StatusCode::NOT_FOUND);

    // 5. Tras la disolución, pueden volver a enviarse una invitación limpiamente
    let (estado_reinvitacion, _) = solicitar(
        &app,
        "POST",
        "/amistades",
        Some(json!({ "usuario_id": beto.id })),
        Some(&token_ana),
    )
    .await;
    assert_eq!(estado_reinvitacion, StatusCode::CREATED);
}
