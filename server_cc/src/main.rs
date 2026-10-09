


use chrono::Utc;

use axum::{Json, Router, routing::get};
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;

// lo mete todo en un bloque asincrono para trampear el async
#[tokio::main]
async fn main(){

    // primero especificamos cual va a ser el puerto de donde va a escuchar el server
    // y dejamos el localhost asi, total si lo llegamos a deployar solo hace falta cambiarle el nombre
    let local_host = "127.0.0.1:3000";
    let listener = tokio::net::TcpListener::bind(local_host).await.unwrap();

    println!("el server esta corriendo en {local_host:?}");


    // magia negra que no se muy bien que hace
    axum::serve(listener, router()).await.unwrap();
}

fn router() -> Router{
    Router::new().route("/ping", get(ping).layer(CorsLayer::permissive()))
}



async fn ping() -> Json<Ping> {
    let now_utc = Utc::now();

    let ms = Ping {
        estado: String::from("ok"),
        mensaje: String::from("Servidor Cuentas Claras activo"),
        version: String::from("0.1.0"),
        timestamp: now_utc.to_rfc3339() 
    };
    
    Json(ms)
}

#[derive(Serialize, Deserialize, Debug)]
struct Ping{
    estado: String,
    mensaje: String,
    version: String,
    timestamp: String
}