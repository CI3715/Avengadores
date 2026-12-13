use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use rust_decimal_macros::dec;
use serde_json::{json, Value};
use server_cc::{
    auth::generar_token,
    config::Config,
    db::{self, GuardarGastoParams},
    division::{CuotaParticipante, ReglaDivision},
    router, validaciones, validaciones_grupos, AppState,
};
use tower::ServiceExt;

fn preparar() -> (Router, AppState, String, String) {
    let state = AppState {
        pool: db::inicializar_db(":memory:").unwrap(),
        config: Config {
            server_host: "127.0.0.1".into(),
            server_port: 0,
            database_url: ":memory:".into(),
            jwt_secret: "secreto-inventado-solo-para-pruebas-mi33".into(),
            jwt_expiracion_minutos: 60,
        },
    };
    db::insertar_usuario(
        &state.pool,
        &db::UsuarioDb {
            id: "ana".into(),
            username: "ana".into(),
            nombre_visible: "Ana".into(),
            correo_normalizado: "ana@example.com".into(),
            correo_original: "ana@example.com".into(),
            password_hash: "hash-inventado".into(),
            creado_en: "2026-12-13T00:00:00Z".into(),
        },
    )
    .unwrap();
    let grupo = db::crear_grupo_con_admin(&state.pool, "Prueba", None, "USD", None, "ana").unwrap();
    let token = generar_token("ana", "ana", &state.config.jwt_secret, 60)
        .unwrap()
        .0;
    (router(state.clone()), state, token, grupo.id)
}

async fn pedir(
    app: &Router,
    metodo: &str,
    ruta: &str,
    token: &str,
    datos: Option<Value>,
) -> (StatusCode, Value) {
    let mut solicitud = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header("authorization", format!("Bearer {token}"));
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
    (estado, serde_json::from_slice(&bytes).unwrap())
}

#[test]
fn limites_de_registro_se_validan_antes_de_argon2() {
    let base = json!({"nombre_de_usuario":"ana", "nombre_visible":"Ana", "correo":"ana@example.com", "contrasena":"clave-inventada-123"});
    for (campo, valor) in [
        ("nombre_visible", "a".repeat(101)),
        ("contrasena", "a".repeat(1025)),
    ] {
        let mut entrada = base.clone();
        entrada[campo] = json!(valor);
        let dto = serde_json::from_value(entrada).unwrap();
        let error = validaciones::validar_registro(&dto).unwrap_err();
        assert_eq!(error.cuerpo.campo.as_deref(), Some(campo));
    }
    let mut entrada = base;
    entrada["nombre_visible"] = json!("á".repeat(100));
    entrada["contrasena"] = json!("x".repeat(1024));
    assert!(validaciones::validar_registro(&serde_json::from_value(entrada).unwrap()).is_ok());
    assert!(validaciones_grupos::validar_nombre_grupo(&"a".repeat(101)).is_err());
    assert!(validaciones_grupos::validar_actividad_grupo(Some(&"a".repeat(51))).is_err());
}

#[tokio::test]
async fn grupo_rechaza_descripcion_fuera_del_contrato() {
    let (app, _, token, _) = preparar();
    let (estado, cuerpo) = pedir(
        &app,
        "POST",
        "/grupos",
        &token,
        Some(json!({
            "nombre":"Prueba", "moneda":"USD", "descripcion":"a".repeat(501)
        })),
    )
    .await;
    assert_eq!(estado, StatusCode::BAD_REQUEST);
    assert_eq!(cuerpo["campo"], "descripcion");
}

#[tokio::test]
async fn invitado_inexistente_devuelve_404_antes_de_comprobar_amistad() {
    let (app, _, token, grupo) = preparar();
    let (estado, cuerpo) = pedir(
        &app,
        "POST",
        &format!("/grupos/{grupo}/miembros"),
        &token,
        Some(json!({"usuario_id":"no-existe"})),
    )
    .await;
    assert_eq!(estado, StatusCode::NOT_FOUND, "{cuerpo}");
}

#[test]
fn sincronizacion_rechaza_monto_corrupto_y_limita_paginacion() {
    let (_, state, _, grupo) = preparar();
    let cuotas = [CuotaParticipante {
        usuario_id: "ana".into(),
        username: "ana".into(),
        monto: dec!(10),
        porcentaje: None,
        incluye_redondeo: false,
    }];
    for _ in 0..3 {
        db::insertar_gasto_con_divisiones(
            &state.pool,
            GuardarGastoParams {
                grupo_id: &grupo,
                concepto: "Compra",
                monto: dec!(10),
                fecha: "2026-12-13",
                pagado_por: "ana",
                regla: ReglaDivision::PartesIguales,
                cuotas: &cuotas,
            },
        )
        .unwrap();
    }
    assert_eq!(
        db::obtener_detalle_grupo_con_balances(&state.pool, &grupo)
            .unwrap()
            .gastos
            .len(),
        3
    );
    let (eventos, cursor, mas) =
        db::consultar_cambios_usuario(&state.pool, "ana", 0, usize::MAX).unwrap();
    assert_eq!(eventos.len(), 3);
    assert_eq!(cursor, 3);
    assert!(!mas);
    assert!(db::consultar_cambios_usuario(&state.pool, "ana", -1, 10).is_err());
    state
        .pool
        .lock()
        .unwrap()
        .execute("UPDATE usuario_cambios SET monto_cuota = 'incorrecto'", [])
        .unwrap();
    assert!(db::consultar_cambios_usuario(&state.pool, "ana", 0, 10).is_err());
}

#[test]
fn busqueda_exacta_no_depende_de_mayusculas() {
    let (_, state, _, _) = preparar();
    assert_eq!(
        db::buscar_por_username(&state.pool, "ANA")
            .unwrap()
            .unwrap()
            .username,
        "ana"
    );
    assert_eq!(
        db::buscar_perfil_publico_por_username(&state.pool, "ANA")
            .unwrap()
            .unwrap()
            .username,
        "ana"
    );
    assert!(db::buscar_por_username(&state.pool, "an")
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn login_rechaza_contrasenas_gigantes_con_error_uniforme() {
    let (app, _, token, _) = preparar();
    let (estado, cuerpo) = pedir(
        &app,
        "POST",
        "/sesiones",
        &token,
        Some(json!({
            "correo":"ana@example.com", "contrasena":"x".repeat(1025)
        })),
    )
    .await;
    assert_eq!(estado, StatusCode::UNAUTHORIZED);
    assert_eq!(cuerpo["codigo"], "CREDENCIALES_INVALIDAS");
}
