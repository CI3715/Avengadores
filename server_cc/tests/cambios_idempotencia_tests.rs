use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use serde_json::{json, Value};
use tower::ServiceExt;

use server_cc::{
    auth::generar_token, config::Config, db, dtos::CambiosResponseDto, router, AppState,
};

fn preparar() -> (Router, AppState) {
    let state = AppState {
        pool: db::inicializar_db(":memory:").unwrap(),
        config: Config {
            server_host: "127.0.0.1".into(),
            server_port: 0,
            database_url: ":memory:".into(),
            jwt_secret: "secreto-exclusivo-de-cambios-idempotencia".into(),
            jwt_expiracion_minutos: 60,
        },
    };
    (router(state.clone()), state)
}

fn crear_usuario(state: &AppState, id: &str, nombre: &str) -> String {
    let correo = format!("{nombre}@example.com");
    db::insertar_usuario(
        &state.pool,
        &db::UsuarioDb {
            id: id.into(),
            username: nombre.into(),
            nombre_visible: nombre.into(),
            correo_normalizado: correo.clone(),
            correo_original: correo,
            password_hash: "no-se-usa-en-esta-prueba".into(),
            creado_en: "2026-11-18T00:00:00Z".into(),
        },
    )
    .unwrap();

    generar_token(id, nombre, &state.config.jwt_secret, 60)
        .unwrap()
        .0
}

async fn solicitar(
    app: &Router,
    metodo: &str,
    ruta: &str,
    token: Option<&str>,
    datos: Option<Value>,
    header_nombre: Option<&str>,
    header_valor: Option<&str>,
) -> (StatusCode, Value) {
    let mut solicitud = Request::builder().method(metodo).uri(ruta);

    if let Some(t) = token {
        solicitud = solicitud.header("authorization", format!("Bearer {t}"));
    }

    if let (Some(n), Some(v)) = (header_nombre, header_valor) {
        solicitud = solicitud.header(n, v);
    }

    let body = match datos {
        Some(datos) => {
            solicitud = solicitud.header("content-type", "application/json");
            Body::from(datos.to_string())
        }
        None => Body::empty(),
    };

    let respuesta = app
        .clone()
        .oneshot(solicitud.body(body).unwrap())
        .await
        .unwrap();
    let estado = respuesta.status();
    let bytes = to_bytes(respuesta.into_body(), 1024 * 1024).await.unwrap();
    let json = serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        panic!("{metodo} {ruta}: {estado}, respuesta sin JSON válido: {error}")
    });
    (estado, json)
}

#[tokio::test]
async fn test_cambios_requiere_autenticacion() {
    let (app, _) = preparar();

    // Petición sin token Bearer debe ser rechazada con 401
    let (status, resp) = solicitar(&app, "GET", "/cambios", None, None, None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(resp["codigo"], "NO_AUTORIZADO");
}

#[tokio::test]
async fn test_cambios_usuario_stream_vacio() {
    let (app, state) = preparar();
    let user_id = "00000000-0000-4000-8000-000000000001";
    let token = crear_usuario(&state, user_id, "carlos");

    let (status, resp) = solicitar(
        &app,
        "GET",
        "/cambios?desde=0",
        Some(&token),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{resp}");
    let cambios: CambiosResponseDto = serde_json::from_value(resp).unwrap();
    assert!(cambios.eventos.is_empty());
    assert_eq!(cambios.nuevo_cursor, 0);
    assert!(!cambios.quedan_mas);
}

#[tokio::test]
async fn test_cambios_cursor_paginacion_y_orden_secuencial() {
    let (app, state) = preparar();
    let ana_id = "00000000-0000-4000-8000-000000000001";
    let beto_id = "00000000-0000-4000-8000-000000000002";

    let ana = crear_usuario(&state, ana_id, "ana");
    let beto = crear_usuario(&state, beto_id, "beto");

    // Crear grupo y añadir a beto
    let (_, grupo) = solicitar(
        &app,
        "POST",
        "/grupos",
        Some(&ana),
        Some(json!({
            "nombre": "Grupo Sincronizacion",
            "moneda": "USD"
        })),
        None,
        None,
    )
    .await;
    let grupo_id = grupo["id"].as_str().unwrap();

    let amistad = db::crear_invitacion_amistad(&state.pool, ana_id, beto_id).unwrap();
    db::responder_invitacion_amistad(&state.pool, &amistad.id, true).unwrap();

    solicitar(
        &app,
        "POST",
        &format!("/grupos/{grupo_id}/miembros"),
        Some(&ana),
        Some(json!({
            "usuario_id": beto_id
        })),
        None,
        None,
    )
    .await;

    solicitar(
        &app,
        "POST",
        &format!("/grupos/{grupo_id}/miembros/yo/respuesta"),
        Some(&beto),
        Some(json!({
            "aceptar": true
        })),
        None,
        None,
    )
    .await;

    // Registrar 3 gastos compartidos
    for i in 1..=3 {
        let payload = json!({
            "concepto": format!("Gasto Prueba {}", i),
            "monto": 20.00 * (i as f64),
            "fecha": "2026-11-18",
            "pagado_por": ana_id,
            "regla": "PARTES_IGUALES",
            "participantes": [
                { "usuario_id": ana_id },
                { "usuario_id": beto_id }
            ]
        });
        let (status, _) = solicitar(
            &app,
            "POST",
            &format!("/grupos/{grupo_id}/gastos"),
            Some(&ana),
            Some(payload),
            None,
            None,
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }

    // Consulta para Beto con límite 2 (Página 1)
    let (status1, resp1) = solicitar(
        &app,
        "GET",
        "/cambios?desde=0&limite=2",
        Some(&beto),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status1, StatusCode::OK, "{resp1}");
    let p1: CambiosResponseDto = serde_json::from_value(resp1).unwrap();
    assert_eq!(p1.eventos.len(), 2);
    assert_eq!(p1.eventos[0].posicion, 1);
    assert_eq!(p1.eventos[0].nombre_grupo, "Grupo Sincronizacion");
    assert_eq!(p1.eventos[0].concepto, "Gasto Prueba 1");
    assert_eq!(p1.eventos[1].posicion, 2);
    assert_eq!(p1.eventos[1].nombre_grupo, "Grupo Sincronizacion");
    assert_eq!(p1.eventos[1].concepto, "Gasto Prueba 2");
    assert_eq!(p1.nuevo_cursor, 2);
    assert!(p1.quedan_mas);

    // Consulta para Beto desde cursor 2 con límite 2 (Página 2)
    let (status2, resp2) = solicitar(
        &app,
        "GET",
        &format!("/cambios?desde={}&limite=2", p1.nuevo_cursor),
        Some(&beto),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status2, StatusCode::OK, "{resp2}");
    let p2: CambiosResponseDto = serde_json::from_value(resp2).unwrap();
    assert_eq!(p2.eventos.len(), 1);
    assert_eq!(p2.eventos[0].posicion, 3);
    assert_eq!(p2.eventos[0].nombre_grupo, "Grupo Sincronizacion");
    assert_eq!(p2.eventos[0].concepto, "Gasto Prueba 3");
    assert_eq!(p2.nuevo_cursor, 3);
    assert!(!p2.quedan_mas);

    // Consulta para Beto desde cursor 3 (Página 3 - Vacía)
    let (status3, resp3) = solicitar(
        &app,
        "GET",
        &format!("/cambios?desde={}&limite=2", p2.nuevo_cursor),
        Some(&beto),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(status3, StatusCode::OK, "{resp3}");
    let p3: CambiosResponseDto = serde_json::from_value(resp3).unwrap();
    assert!(p3.eventos.is_empty());
    assert_eq!(p3.nuevo_cursor, 3);
    assert!(!p3.quedan_mas);
}

#[tokio::test]
async fn test_idempotencia_exhaustiva_servidor() {
    let (app, state) = preparar();
    let ana_id = "00000000-0000-4000-8000-000000000001";
    let beto_id = "00000000-0000-4000-8000-000000000002";

    let ana = crear_usuario(&state, ana_id, "ana");
    let beto = crear_usuario(&state, beto_id, "beto");

    let (_, grupo) = solicitar(
        &app,
        "POST",
        "/grupos",
        Some(&ana),
        Some(json!({
            "nombre": "Grupo Idemp Exh",
            "moneda": "USD"
        })),
        None,
        None,
    )
    .await;
    let grupo_id = grupo["id"].as_str().unwrap();

    let amistad = db::crear_invitacion_amistad(&state.pool, ana_id, beto_id).unwrap();
    db::responder_invitacion_amistad(&state.pool, &amistad.id, true).unwrap();

    solicitar(
        &app,
        "POST",
        &format!("/grupos/{grupo_id}/miembros"),
        Some(&ana),
        Some(json!({
            "usuario_id": beto_id
        })),
        None,
        None,
    )
    .await;

    solicitar(
        &app,
        "POST",
        &format!("/grupos/{grupo_id}/miembros/yo/respuesta"),
        Some(&beto),
        Some(json!({
            "aceptar": true
        })),
        None,
        None,
    )
    .await;

    let clave = "clave-idempotencia-exhaustiva-001";
    let ruta_gasto = format!("/grupos/{grupo_id}/gastos");

    let payload1 = json!({
        "concepto": "Alojamiento Hotel",
        "monto": 120.00,
        "fecha": "2026-11-18",
        "pagado_por": ana_id,
        "regla": "PARTES_IGUALES",
        "participantes": [
            { "usuario_id": ana_id },
            { "usuario_id": beto_id }
        ]
    });

    // 1. Envío inicial -> 201 Created
    let (s1, r1) = solicitar(
        &app,
        "POST",
        &ruta_gasto,
        Some(&ana),
        Some(payload1.clone()),
        Some("Idempotency-Key"),
        Some(clave),
    )
    .await;
    assert_eq!(s1, StatusCode::CREATED, "{r1}");
    let gasto_id = r1["id"].as_str().unwrap();

    // 2. Reintento idéntico -> 200 OK con mismo id
    let (s2, r2) = solicitar(
        &app,
        "POST",
        &ruta_gasto,
        Some(&ana),
        Some(payload1.clone()),
        Some("Idempotency-Key"),
        Some(clave),
    )
    .await;
    assert_eq!(s2, StatusCode::OK, "{r2}");
    assert_eq!(r2["id"].as_str().unwrap(), gasto_id);

    // 3. Reintento con mismo key pero monto cambiado -> 409 Conflict
    let mut payload_alterado = payload1.clone();
    payload_alterado["monto"] = json!(150.00);
    let (s3, r3) = solicitar(
        &app,
        "POST",
        &ruta_gasto,
        Some(&ana),
        Some(payload_alterado),
        Some("Idempotency-Key"),
        Some(clave),
    )
    .await;
    assert_eq!(s3, StatusCode::CONFLICT, "{r3}");
    assert_eq!(r3["codigo"], "CONFLICTO");

    // 4. Mismo Idempotency-Key pero emitido por otro usuario (Beto) -> Clave aislada por usuario -> 201 Created
    let payload_beto = json!({
        "concepto": "Desayuno Beto",
        "monto": 30.00,
        "fecha": "2026-11-18",
        "pagado_por": beto_id,
        "regla": "PARTES_IGUALES",
        "participantes": [
            { "usuario_id": ana_id },
            { "usuario_id": beto_id }
        ]
    });
    let (s4, r4) = solicitar(
        &app,
        "POST",
        &ruta_gasto,
        Some(&beto),
        Some(payload_beto),
        Some("Idempotency-Key"),
        Some(clave),
    )
    .await;
    assert_eq!(s4, StatusCode::CREATED, "{r4}");
    assert_ne!(r4["id"].as_str().unwrap(), gasto_id);
}
