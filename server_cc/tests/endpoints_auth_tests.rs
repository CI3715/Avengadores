use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use tower::ServiceExt;

use server_cc::{
    AppState,
    auth::{generar_token, validar_token, verificar_password},
    config::Config,
    db::{buscar_por_correo, inicializar_db},
    router,
};

fn preparar() -> (Router, AppState) {
    let state = AppState {
        pool: inicializar_db(":memory:").unwrap(),
        config: Config {
            server_host: "127.0.0.1".into(),
            server_port: 0,
            database_url: ":memory:".into(),
            jwt_secret: "secreto-exclusivo-para-pruebas".into(),
            jwt_expiracion_minutos: 60,
        },
    };
    (router(state.clone()), state)
}

fn registro() -> Value {
    json!({
        "nombre_de_usuario": "nazareth",
        "nombre_visible": "Nazareth Colmenares",
        "correo": "nazareth@example.com",
        "contrasena": "MiClaveSegura123"
    })
}

async fn solicitar(
    app: &Router,
    metodo: &str,
    ruta: &str,
    datos: Option<Value>,
    token: Option<&str>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(metodo).uri(ruta);

    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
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
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();

    let estado = respuesta.status();
    let bytes = to_bytes(respuesta.into_body(), 1024 * 1024).await.unwrap();
    let json = serde_json::from_slice(&bytes).expect("La respuesta debe ser JSON");

    (estado, json)
}

fn comprobar_error(cuerpo: &Value, campo: Option<&str>) {
    assert!(cuerpo["codigo"].is_string());
    assert!(cuerpo["mensaje"].is_string());
    assert_eq!(cuerpo["campo"], json!(campo));
}

#[tokio::test]
async fn registro_login_perfil_y_hash() {
    let (app, state) = preparar();

    let (estado, usuario) = solicitar(&app, "POST", "/usuarios", Some(registro()), None).await;
    assert_eq!(estado, StatusCode::CREATED);
    assert_eq!(usuario["nombre_de_usuario"], "nazareth");
    assert!(usuario.get("contrasena").is_none());
    assert!(usuario.get("password_hash").is_none());
    assert_eq!(usuario.as_object().unwrap().len(), 5);

    let almacenado = buscar_por_correo(&state.pool, "nazareth@example.com")
        .unwrap()
        .unwrap();

    assert_ne!(almacenado.password_hash, "MiClaveSegura123");
    assert!(almacenado.password_hash.starts_with("$argon2id$"));
    assert!(verificar_password(
        "MiClaveSegura123",
        &almacenado.password_hash
    ));
    assert!(!verificar_password("otra-clave", &almacenado.password_hash));

    let (estado, sesion) = solicitar(
        &app,
        "POST",
        "/sesiones",
        Some(json!({
            "correo": " NAZARETH@EXAMPLE.COM ",
            "contrasena": "MiClaveSegura123"
        })),
        None,
    )
    .await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(sesion["usuario"], usuario);

    let token = sesion["token"].as_str().unwrap();
    let claims = validar_token(token, &state.config.jwt_secret).unwrap();
    assert_eq!(claims.exp - claims.iat, 3600);
    assert_eq!(claims.sub, almacenado.id);

    let expiracion =
        chrono::DateTime::parse_from_rfc3339(sesion["expira_en"].as_str().unwrap()).unwrap();
    assert_eq!(expiracion.timestamp() as usize, claims.exp);

    let (estado, perfil) = solicitar(&app, "GET", "/usuarios/yo", None, Some(token)).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(perfil, usuario);
}

#[tokio::test]
async fn rechaza_duplicados_de_correo_y_usuario() {
    let (app, _) = preparar();
    assert_eq!(
        solicitar(&app, "POST", "/usuarios", Some(registro()), None)
            .await
            .0,
        StatusCode::CREATED
    );

    let mut datos = registro();
    datos["nombre_de_usuario"] = json!("otra_persona");
    datos["correo"] = json!(" NAZARETH@EXAMPLE.COM ");
    let (estado, error) = solicitar(&app, "POST", "/usuarios", Some(datos), None).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(error["mensaje"], "Ese correo ya está registrado.");
    comprobar_error(&error, Some("correo"));

    let mut datos = registro();
    datos["correo"] = json!("otro@example.com");
    let (estado, error) = solicitar(&app, "POST", "/usuarios", Some(datos), None).await;
    assert_eq!(estado, StatusCode::CONFLICT);
    assert_eq!(error["mensaje"], "Ese nombre de usuario ya está en uso.");
    comprobar_error(&error, Some("nombre_de_usuario"));
}

#[tokio::test]
async fn rechaza_campos_invalidos() {
    let (app, _) = preparar();

    for (campo, valor) in [
        ("nombre_de_usuario", "ab"),
        ("nombre_de_usuario", "Usuario!"),
        ("nombre_visible", "   "),
        ("correo", "correo-invalido"),
        ("correo", "a@-dominio.com"),
        ("contrasena", "123456789"),
    ] {
        let mut datos = registro();
        datos[campo] = json!(valor);
        let (estado, error) = solicitar(&app, "POST", "/usuarios", Some(datos), None).await;
        assert_eq!(estado, StatusCode::BAD_REQUEST);
        comprobar_error(&error, Some(campo));
    }
}

#[tokio::test]
async fn login_devuelve_el_mismo_error_para_ambos_casos() {
    let (app, _) = preparar();
    solicitar(&app, "POST", "/usuarios", Some(registro()), None).await;

    let mut errores = Vec::new();
    for correo in ["nazareth@example.com", "inexistente@example.com"] {
        let (estado, error) = solicitar(
            &app,
            "POST",
            "/sesiones",
            Some(json!({
                "correo": correo,
                "contrasena": "ClaveIncorrecta123"
            })),
            None,
        )
        .await;

        assert_eq!(estado, StatusCode::UNAUTHORIZED);
        assert_eq!(error["mensaje"], "Correo o contraseña incorrectos.");
        comprobar_error(&error, None);
        errores.push(error);
    }

    assert_eq!(errores[0], errores[1]);
}

#[tokio::test]
async fn perfil_rechaza_tokens_ausentes_alterados_y_vencidos() {
    let (app, state) = preparar();
    solicitar(&app, "POST", "/usuarios", Some(registro()), None).await;

    let usuario = buscar_por_correo(&state.pool, "nazareth@example.com")
        .unwrap()
        .unwrap();

    let (vencido, _) =
        generar_token(&usuario.id, &usuario.username, &state.config.jwt_secret, -5).unwrap();

    let (firma_incorrecta, _) =
        generar_token(&usuario.id, &usuario.username, "secreto-diferente", 60).unwrap();

    for token in [
        None,
        Some("token-alterado"),
        Some(vencido.as_str()),
        Some(firma_incorrecta.as_str()),
    ] {
        let (estado, error) = solicitar(&app, "GET", "/usuarios/yo", None, token).await;
        assert_eq!(estado, StatusCode::UNAUTHORIZED);
        comprobar_error(&error, None);
    }
}

#[tokio::test]
async fn entradas_json_invalidas_devuelven_error_uniforme() {
    let (app, _) = preparar();

    for ruta in ["/usuarios", "/sesiones"] {
        let (estado, error) = solicitar(&app, "POST", ruta, Some(json!({})), None).await;
        assert_eq!(estado, StatusCode::BAD_REQUEST);
        comprobar_error(&error, None);

        let respuesta = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(ruta)
                    .header("content-type", "application/json")
                    .body(Body::from("{"))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);
        let bytes = to_bytes(respuesta.into_body(), 1024 * 1024).await.unwrap();
        let error: Value = serde_json::from_slice(&bytes).unwrap();
        comprobar_error(&error, None);
    }
}

#[tokio::test]
async fn contrasenas_iguales_tienen_sales_distintas() {
    let (app, state) = preparar();
    solicitar(&app, "POST", "/usuarios", Some(registro()), None).await;

    let mut otro = registro();
    otro["nombre_de_usuario"] = json!("otro_usuario");
    otro["correo"] = json!("otro@example.com");
    assert_eq!(
        solicitar(&app, "POST", "/usuarios", Some(otro), None)
            .await
            .0,
        StatusCode::CREATED
    );

    let primero = buscar_por_correo(&state.pool, "nazareth@example.com")
        .unwrap()
        .unwrap();
    let segundo = buscar_por_correo(&state.pool, "otro@example.com")
        .unwrap()
        .unwrap();

    assert_ne!(primero.password_hash, segundo.password_hash);
}
