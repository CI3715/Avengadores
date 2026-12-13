pub mod auth;
pub mod config;
pub mod db;
pub mod division;
pub mod dtos;
pub mod errores;
pub mod handlers;
pub mod sincronizacion_helpers;
pub mod validaciones;
pub mod validaciones_grupos;

use axum::{
    http::{
        header::{AUTHORIZATION, CONTENT_TYPE},
        HeaderName, HeaderValue, Method,
    },
    routing::get,
    Json, Router,
};
use chrono::Utc;
use config::Config;
use db::DbPool;
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;

/// Estado global compartido del servidor Axum.
///
/// Contiene la conexión thread-safe a la base de datos de usuarios (SQLite)
/// y la configuración del entorno (puerto, secreto JWT, vigencia de sesión).
#[derive(Clone)]
pub struct AppState {
    pub pool: DbPool,
    pub config: Config,
}

/// Construye las rutas de la aplicación asociando el estado compartido.
pub fn router(state: AppState) -> Router {
    Router::new()
        // =====================================================================
        // Salud y Monitoreo (Entrega 1)
        // =====================================================================
        .route("/ping", get(ping))
        // =====================================================================
        // Autenticación y Cuentas (Entrega 5)
        // =====================================================================
        .route(
            "/sesiones",
            axum::routing::post(handlers::sesiones::iniciar_sesion),
        )
        // Directorio Seguro y Registro (RF-SOC-04)
        .route(
            "/usuarios",
            axum::routing::post(handlers::usuarios::registrar_usuario)
                .get(handlers::usuarios::buscar_usuario_exacto),
        )
        .route("/usuarios/yo", get(handlers::usuarios::obtener_perfil))
        // =====================================================================
        // Red Social y Amistades (Entrega 6 - RF-SOC-05, RF-SOC-06, INV-10)
        // =====================================================================
        // Invitaciones y listado general de amistades
        .route(
            "/amistades",
            axum::routing::post(handlers::amistades::invitar_amigo)
                .get(handlers::amistades::listar_amistades),
        )
        // Respuesta exclusiva del destinatario (aceptar o rechazar)
        .route(
            "/amistades/{id}/respuesta",
            axum::routing::post(handlers::amistades::responder_invitacion),
        )
        // Revocación bilateral de amistad
        .route(
            "/amistades/{id}",
            axum::routing::delete(handlers::amistades::eliminar_amistad),
        )
        // =====================================================================
        // Grupos Colaborativos y Gastos Compartidos (Entrega 6 - RF-COM-01..08)
        // =====================================================================
        .merge(handlers::grupos::rutas())
        .merge(handlers::gastos::rutas())
        // =====================================================================
        // Sincronización y Log de Cambios (Entrega 7 - ADR-15, RF-COM-10)
        // =====================================================================
        .merge(handlers::cambios::rutas())
        // Orígenes de la aplicación y desarrollo; las llamadas nativas no necesitan Origin.
        .layer(
            CorsLayer::new()
                .allow_origin([
                    HeaderValue::from_static("http://localhost:1420"),
                    HeaderValue::from_static("http://127.0.0.1:1420"),
                    HeaderValue::from_static("tauri://localhost"),
                    HeaderValue::from_static("http://tauri.localhost"),
                    HeaderValue::from_static("https://tauri.localhost"),
                ])
                .allow_methods([Method::GET, Method::POST, Method::DELETE])
                .allow_headers([
                    AUTHORIZATION,
                    CONTENT_TYPE,
                    HeaderName::from_static("idempotency-key"),
                ]),
        )
        .with_state(state)
}

pub async fn ping() -> Json<Ping> {
    let now_utc = Utc::now();

    let ms = Ping {
        estado: String::from("ok"),
        mensaje: String::from("Servidor Cuentas Claras activo"),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: now_utc.to_rfc3339(),
    };

    Json(ms)
}

#[derive(Serialize, Deserialize)]
pub struct Ping {
    pub estado: String,
    pub mensaje: String,
    pub version: String,
    pub timestamp: String,
}
