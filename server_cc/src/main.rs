use server_cc::config::Config;
use server_cc::db::inicializar_db;
use server_cc::{router, AppState};

#[tokio::main]
async fn main() {
    // 1. Cargar configuración desde entorno / .env
    let config = Config::desde_entorno();
    let bind_addr = config.direccion_bind();

    // 2. Inicializar la base de datos SQLite del servidor (INV-16 / RES-04)
    let pool = inicializar_db(&config.database_url)
        .expect("Fallo crítico: No se pudo inicializar la base de datos SQLite del servidor");

    let state = AppState {
        pool,
        config: config.clone(),
    };

    // 3. Crear listener TCP
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .unwrap_or_else(|e| panic!("Error al vincular el puerto {}: {}", bind_addr, e));

    println!("========================================================");
    println!(" Servidor Cuentas Claras activo en http://{}", bind_addr);
    println!(" Base de datos: {}", config.database_url);
    println!(
        " Vigencia de tokens: {} minutos",
        config.jwt_expiracion_minutos
    );
    println!("========================================================");

    // 4. Iniciar servicio Axum
    axum::serve(listener, router(state)).await.unwrap();
}
