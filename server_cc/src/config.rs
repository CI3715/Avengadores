use std::env;

/// Configuración centralizada del servidor `server_cc`.
/// Las variables se cargan desde el entorno o archivo `.env` vía `dotenvy`.
#[derive(Debug, Clone)]
pub struct Config {
    pub server_host: String,
    pub server_port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expiracion_minutos: i64,
}

impl Config {
    /// Carga la configuración del servidor leyendo variables de entorno.
    /// Si existe un archivo `.env`, se carga automáticamente.
    pub fn desde_entorno() -> Self {
        dotenvy::dotenv().ok();

        let server_host = env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let server_port = env::var("SERVER_PORT")
            .ok()
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(3000);

        let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| "server_cc.db".to_string());

        // Secreto para firma de tokens JWT (RES-07).
        // En desarrollo local provee un fallback seguro si no fue configurado.
        let jwt_secret = env::var("JWT_SECRET")
            .unwrap_or_else(|_| "super_secreto_cuentas_claras_lab_2026_default".to_string());

        let jwt_expiracion_minutos = env::var("JWT_EXPIRACION_MINUTOS")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(60);

        Self {
            server_host,
            server_port,
            database_url,
            jwt_secret,
            jwt_expiracion_minutos,
        }
    }

    /// Retorna la dirección de enlace en formato `host:port`.
    pub fn direccion_bind(&self) -> String {
        format!("{}:{}", self.server_host, self.server_port)
    }
}
