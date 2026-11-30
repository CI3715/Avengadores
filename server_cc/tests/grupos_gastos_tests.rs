use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use rust_decimal_macros::dec;
use serde_json::{json, Value};
use tower::ServiceExt;

use server_cc::{
    auth::generar_token,
    config::Config,
    db,
    dtos::{GastoResponseDto, GrupoDetalleResponseDto},
    router, AppState,
};

fn preparar() -> (Router, AppState) {
    let state = AppState {
        pool: db::inicializar_db(":memory:").unwrap(),
        config: Config {
            server_host: "127.0.0.1".into(),
            server_port: 0,
            database_url: ":memory:".into(),
            jwt_secret: "secreto-exclusivo-de-esta-prueba".into(),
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
            creado_en: "2026-11-10T00:00:00Z".into(),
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
    token: &str,
    datos: Option<Value>,
) -> (StatusCode, Value) {
    solicitar_con_header(app, metodo, ruta, token, datos, None, None).await
}

async fn solicitar_con_header(
    app: &Router,
    metodo: &str,
    ruta: &str,
    token: &str,
    datos: Option<Value>,
    header_nombre: Option<&str>,
    header_valor: Option<&str>,
) -> (StatusCode, Value) {
    let mut solicitud = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header("authorization", format!("Bearer {token}"));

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
async fn flujo_de_grupo_invitacion_gasto_y_balances() {
    let (app, state) = preparar();
    let ana_id = "00000000-0000-4000-8000-000000000001";
    let beto_id = "00000000-0000-4000-8000-000000000002";
    let carla_id = "00000000-0000-4000-8000-000000000003";

    let ana = crear_usuario(&state, ana_id, "ana");
    let beto = crear_usuario(&state, beto_id, "beto");
    let carla = crear_usuario(&state, carla_id, "carla");

    let (estado, grupo) = solicitar(
        &app,
        "POST",
        "/grupos",
        &ana,
        Some(json!({
            "nombre": "  Viaje a Mérida  ",
            "moneda": " usd "
        })),
    )
    .await;
    assert_eq!(estado, StatusCode::CREATED, "{grupo}");
    assert_eq!(grupo["nombre"], "Viaje a Mérida");
    assert_eq!(grupo["moneda"], "USD");
    assert_eq!(grupo["creado_por"], ana_id);
    assert_eq!(grupo["cantidad_miembros"], 1);
    assert_eq!(grupo["cantidad_gastos"], 0);

    let grupo_id = grupo["id"].as_str().unwrap();
    let detalle = format!("/grupos/{grupo_id}");
    let miembros = format!("{detalle}/miembros");
    let gastos = format!("{detalle}/gastos");

    let (estado, inicial) = solicitar(&app, "GET", &detalle, &ana, None).await;
    assert_eq!(estado, StatusCode::OK, "{inicial}");
    assert_eq!(inicial["miembros"][0]["rol"], "ADMIN");
    assert_eq!(inicial["miembros"][0]["estado"], "ACEPTADO");

    let datos_invitacion = json!({"usuario_id": beto_id});
    let (estado, _) = solicitar(
        &app,
        "POST",
        &miembros,
        &ana,
        Some(datos_invitacion.clone()),
    )
    .await;
    assert_eq!(estado, StatusCode::FORBIDDEN);

    let amistad = db::crear_invitacion_amistad(&state.pool, ana_id, beto_id).unwrap();
    db::responder_invitacion_amistad(&state.pool, &amistad.id, true).unwrap();

    let (estado, invitacion) =
        solicitar(&app, "POST", &miembros, &ana, Some(datos_invitacion)).await;
    assert_eq!(estado, StatusCode::CREATED, "{invitacion}");
    assert_eq!(invitacion["estado"], "PENDIENTE");

    let (estado, listado) = solicitar(&app, "GET", "/grupos", &beto, None).await;
    assert_eq!(estado, StatusCode::OK, "{listado}");
    assert_eq!(listado["invitaciones_pendientes"][0]["grupo_id"], grupo_id);
    assert_eq!(
        listado["invitaciones_pendientes"][0]["invitado_por_username"],
        "ana"
    );
    assert_eq!(
        listado["invitaciones_pendientes"][0]["invitado_por_nombre"],
        "ana"
    );

    let inexistente = "/grupos/00000000-0000-4000-8000-000000000099";
    let gastos_inexistentes = format!("{inexistente}/gastos");

    for (metodo, real, falso, body) in [
        ("GET", detalle.as_str(), inexistente, None),
        (
            "POST",
            gastos.as_str(),
            gastos_inexistentes.as_str(),
            Some(json!({})),
        ),
    ] {
        let esperado = solicitar(&app, metodo, falso, &ana, body.clone()).await;
        assert_eq!(esperado.0, StatusCode::NOT_FOUND);

        for token in [&beto, &carla] {
            let recibido = solicitar(&app, metodo, real, token, body.clone()).await;
            assert_eq!(recibido, esperado);
        }
    }

    let respuesta = format!("{miembros}/yo/respuesta");
    let (estado, miembro) = solicitar(
        &app,
        "POST",
        &respuesta,
        &beto,
        Some(json!({"aceptar": true})),
    )
    .await;
    assert_eq!(estado, StatusCode::OK, "{miembro}");
    assert_eq!(miembro["estado"], "ACEPTADO");

    let (estado, _) = solicitar(
        &app,
        "POST",
        &miembros,
        &beto,
        Some(json!({"usuario_id": carla_id})),
    )
    .await;
    assert_eq!(estado, StatusCode::FORBIDDEN);

    let gasto = json!({
        "concepto": "Transporte",
        "monto": "10.01",
        "fecha": "2026-11-10",
        "pagado_por": ana_id,
        "regla": "PARTES_IGUALES",
        "participantes": [
            {"usuario_id": beto_id},
            {"usuario_id": ana_id}
        ]
    });

    let mut ajeno = gasto.clone();
    ajeno["participantes"][0]["usuario_id"] = json!(carla_id);
    let (estado, error) = solicitar(&app, "POST", &gastos, &ana, Some(ajeno)).await;
    assert_eq!(estado, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(error["campo"], "participantes");

    for (regla, primero, segundo) in [
        ("PORCENTAJES", "50", "45"),
        ("MONTOS_FIJOS", "5.00", "5.00"),
    ] {
        let mut invalido = gasto.clone();
        invalido["regla"] = json!(regla);
        invalido["participantes"][0]["valor"] = json!(primero);
        invalido["participantes"][1]["valor"] = json!(segundo);

        let (estado, error) = solicitar(&app, "POST", &gastos, &ana, Some(invalido)).await;
        assert_eq!(estado, StatusCode::BAD_REQUEST, "{error}");
        assert!(error["mensaje"].is_string(), "{error}");
    }

    let (estado, creado) = solicitar(&app, "POST", &gastos, &ana, Some(gasto)).await;
    assert_eq!(estado, StatusCode::CREATED, "{creado}");
    let creado: GastoResponseDto = serde_json::from_value(creado).unwrap();

    let cuota_ana = creado
        .divisiones
        .iter()
        .find(|cuota| cuota.usuario_id == ana_id)
        .unwrap();
    let cuota_beto = creado
        .divisiones
        .iter()
        .find(|cuota| cuota.usuario_id == beto_id)
        .unwrap();
    assert_eq!(cuota_ana.monto, dec!(5.01));
    assert_eq!(cuota_beto.monto, dec!(5.00));

    let (estado, resultado) = solicitar(&app, "GET", &detalle, &beto, None).await;
    assert_eq!(estado, StatusCode::OK, "{resultado}");
    let resultado: GrupoDetalleResponseDto = serde_json::from_value(resultado).unwrap();

    assert_eq!(resultado.gastos.len(), 1);
    assert_eq!(resultado.grupo.cantidad_miembros, 2);
    assert_eq!(resultado.grupo.cantidad_gastos, 1);
    let balance_ana = resultado
        .balances
        .iter()
        .find(|b| b.usuario_id == ana_id)
        .unwrap();
    let balance_beto = resultado
        .balances
        .iter()
        .find(|b| b.usuario_id == beto_id)
        .unwrap();
    assert_eq!(balance_ana.balance, dec!(5.00));
    assert_eq!(balance_beto.balance, dec!(-5.00));
    assert_eq!(balance_ana.balance + balance_beto.balance, dec!(0));
}

#[tokio::test]
async fn test_crear_grupo_valida_actividad_vacia() {
    let (app, state) = preparar();
    let ana_id = "00000000-0000-4000-8000-000000000001";
    let ana = crear_usuario(&state, ana_id, "ana");

    // Actividad enviada con espacios en blanco -> debe fallar con 400 y campo 'actividad'
    let (estado, error) = solicitar(
        &app,
        "POST",
        "/grupos",
        &ana,
        Some(json!({
            "nombre": "Grupo Prueba",
            "moneda": "USD",
            "actividad": "   "
        })),
    )
    .await;

    assert_eq!(estado, StatusCode::BAD_REQUEST);
    assert_eq!(error["codigo"], "VALIDACION");
    assert_eq!(error["campo"], "actividad");
}

#[tokio::test]
async fn test_idempotencia_gastos_201_200_409() {
    let (app, state) = preparar();
    let ana_id = "00000000-0000-4000-8000-000000000001";
    let beto_id = "00000000-0000-4000-8000-000000000002";

    let ana = crear_usuario(&state, ana_id, "ana");
    let beto = crear_usuario(&state, beto_id, "beto");

    let (_, grupo) = solicitar(
        &app,
        "POST",
        "/grupos",
        &ana,
        Some(json!({
            "nombre": "Grupo Idempotencia",
            "moneda": "USD"
        })),
    )
    .await;
    let grupo_id = grupo["id"].as_str().unwrap();

    // Hacemos amigos a Ana y Beto para poder invitarlo
    let amistad = db::crear_invitacion_amistad(&state.pool, ana_id, beto_id).unwrap();
    db::responder_invitacion_amistad(&state.pool, &amistad.id, true).unwrap();

    // Invitar y aceptar a beto
    let (estado_inv, invitacion) = solicitar(
        &app,
        "POST",
        &format!("/grupos/{grupo_id}/miembros"),
        &ana,
        Some(json!({
            "usuario_id": beto_id
        })),
    )
    .await;
    assert_eq!(estado_inv, StatusCode::CREATED, "{invitacion}");

    let (estado_resp, miembro) = solicitar(
        &app,
        "POST",
        &format!("/grupos/{grupo_id}/miembros/yo/respuesta"),
        &beto,
        Some(json!({"aceptar": true})),
    )
    .await;
    assert_eq!(estado_resp, StatusCode::OK, "{miembro}");

    let payload_gasto = json!({
        "concepto": "Cena Compartida",
        "monto": 60.00,
        "fecha": "2026-11-18",
        "pagado_por": ana_id,
        "regla": "PARTES_IGUALES",
        "participantes": [
            { "usuario_id": ana_id },
            { "usuario_id": beto_id }
        ]
    });

    let header_key = "Idempotency-Key";
    let idempotency_val = "uuid-test-clave-12345";

    // 1. Primer envío con Idempotency-Key: debe retornar 201 Created
    let (status1, resp1) = solicitar_con_header(
        &app,
        "POST",
        &format!("/grupos/{grupo_id}/gastos"),
        &ana,
        Some(payload_gasto.clone()),
        Some(header_key),
        Some(idempotency_val),
    )
    .await;
    assert_eq!(status1, StatusCode::CREATED, "{resp1}");
    let gasto_id = resp1["id"].as_str().unwrap();
    assert_eq!(resp1["concepto"], "Cena Compartida");

    // 2. Reintento con idéntica Idempotency-Key y payload: debe retornar 200 OK con el mismo cuerpo
    let (status2, resp2) = solicitar_con_header(
        &app,
        "POST",
        &format!("/grupos/{grupo_id}/gastos"),
        &ana,
        Some(payload_gasto.clone()),
        Some(header_key),
        Some(idempotency_val),
    )
    .await;
    assert_eq!(status2, StatusCode::OK, "{resp2}");
    assert_eq!(resp2["id"].as_str().unwrap(), gasto_id);

    // Verificar que en base de datos solo existe 1 gasto registrado (no duplicado)
    let (_, detalle) = solicitar(&app, "GET", &format!("/grupos/{grupo_id}"), &ana, None).await;
    assert_eq!(detalle["gastos"].as_array().unwrap().len(), 1);

    // 3. Envío con misma Idempotency-Key pero payload discrepante (monto modificado): debe retornar 409 Conflict
    let payload_modificado = json!({
        "concepto": "Cena Compartida",
        "monto": 90.00,
        "fecha": "2026-11-18",
        "pagado_por": ana_id,
        "regla": "PARTES_IGUALES",
        "participantes": [
            { "usuario_id": ana_id },
            { "usuario_id": beto_id }
        ]
    });
    let (status3, resp3) = solicitar_con_header(
        &app,
        "POST",
        &format!("/grupos/{grupo_id}/gastos"),
        &ana,
        Some(payload_modificado),
        Some(header_key),
        Some(idempotency_val),
    )
    .await;
    assert_eq!(status3, StatusCode::CONFLICT, "{resp3}");
    assert_eq!(resp3["codigo"], "CONFLICTO");
}
