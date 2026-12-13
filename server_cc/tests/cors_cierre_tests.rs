use axum::{
    body::Body,
    http::{
        header::{
            ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN,
        },
        Request, StatusCode,
    },
    Router,
};
use server_cc::{config::Config, db, router, AppState};
use tower::ServiceExt;

fn app() -> Router {
    router(AppState {
        pool: db::inicializar_db(":memory:").unwrap(),
        config: Config {
            server_host: "127.0.0.1".into(),
            server_port: 0,
            database_url: ":memory:".into(),
            jwt_secret: "secreto-inventado-solo-para-pruebas-cors".into(),
            jwt_expiracion_minutos: 60,
        },
    })
}

#[tokio::test]
async fn origen_autorizado_recibe_cabecera_especifica() {
    let respuesta = app()
        .oneshot(
            Request::builder()
                .uri("/ping")
                .header("origin", "http://localhost:1420")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(respuesta.status(), StatusCode::OK);
    assert_eq!(
        respuesta.headers()[ACCESS_CONTROL_ALLOW_ORIGIN],
        "http://localhost:1420"
    );
}

#[tokio::test]
async fn origen_ajeno_no_recibe_permiso_cors() {
    let respuesta = app()
        .oneshot(
            Request::builder()
                .uri("/ping")
                .header("origin", "https://sitio-ajeno.example")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    // CORS limita lo que el navegador puede leer; no convierte /ping en privado.
    assert_eq!(respuesta.status(), StatusCode::OK);
    assert!(respuesta
        .headers()
        .get(ACCESS_CONTROL_ALLOW_ORIGIN)
        .is_none());
}

#[tokio::test]
async fn cliente_nativo_sin_origin_sigue_funcionando() {
    let respuesta = app()
        .oneshot(Request::builder().uri("/ping").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(respuesta.status(), StatusCode::OK);
}

#[tokio::test]
async fn preflight_permite_post_y_encabezados_necesarios() {
    let respuesta = app()
        .oneshot(
            Request::builder()
                .method("OPTIONS")
                .uri("/grupos")
                .header("origin", "http://localhost:1420")
                .header("access-control-request-method", "POST")
                .header(
                    "access-control-request-headers",
                    "authorization,content-type,idempotency-key",
                )
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(respuesta.status().is_success());
    assert_eq!(
        respuesta.headers()[ACCESS_CONTROL_ALLOW_ORIGIN],
        "http://localhost:1420"
    );
    assert!(respuesta.headers()[ACCESS_CONTROL_ALLOW_METHODS]
        .to_str()
        .unwrap()
        .contains("POST"));
    let cabeceras = respuesta.headers()[ACCESS_CONTROL_ALLOW_HEADERS]
        .to_str()
        .unwrap()
        .to_ascii_lowercase();
    for nombre in ["authorization", "content-type", "idempotency-key"] {
        assert!(cabeceras.contains(nombre));
    }
}

#[tokio::test]
async fn cors_no_sustituye_la_autenticacion() {
    let respuesta = app()
        .oneshot(
            Request::builder()
                .uri("/grupos")
                .header("origin", "http://localhost:1420")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(respuesta.status(), StatusCode::UNAUTHORIZED);
}
