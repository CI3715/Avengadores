use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
};
use server_cc::{config::Config, db, router, AppState};
use tower::ServiceExt;

#[tokio::test]
async fn ping_publica_la_version_del_paquete_servidor() {
    let state = AppState {
        pool: db::inicializar_db(":memory:").unwrap(),
        config: Config {
            server_host: "127.0.0.1".into(),
            server_port: 0,
            database_url: ":memory:".into(),
            jwt_secret: "secreto-inventado-para-prueba-del-contrato".into(),
            jwt_expiracion_minutos: 60,
        },
    };
    let respuesta = router(state)
        .oneshot(Request::builder().uri("/ping").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(respuesta.status(), StatusCode::OK);
    let bytes = to_bytes(respuesta.into_body(), 1024 * 1024).await.unwrap();
    let cuerpo: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(cuerpo["version"], env!("CARGO_PKG_VERSION"));
}
