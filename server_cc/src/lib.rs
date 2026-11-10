pub mod validaciones_grupos;
pub mod auth;
pub mod config;
pub mod db;
pub mod division;
pub mod dtos;
pub mod errores;
pub mod handlers;
pub mod validaciones;

use axum::{Json, Router, routing::get};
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
        // Ruta de salud de la Entrega 1 (preservada intacta)
        .route("/ping", get(ping))
        .route(
            "/sesiones",
            axum::routing::post(handlers::sesiones::iniciar_sesion),
        )
        .route(
            "/usuarios",
            axum::routing::post(handlers::usuarios::registrar_usuario),
        )
        .route("/usuarios/yo", get(handlers::usuarios::obtener_perfil))
        .merge(handlers::grupos::rutas())
        .merge(handlers::gastos::rutas())
        .layer(CorsLayer::permissive())
        .with_state(state)
}

pub async fn ping() -> Json<Ping> {
    let now_utc = Utc::now();

    let ms = Ping {
        estado: String::from("ok"),
        mensaje: String::from("Servidor Cuentas Claras activo"),
        version: String::from("0.2.0"),
        timestamp: now_utc.to_rfc3339(),
    };

    Json(ms)
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Ping {
    pub estado: String,
    pub mensaje: String,
    pub version: String,
    pub timestamp: String,
}



