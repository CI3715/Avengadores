use std::env;

/// Interpreta el puerto del servidor: usa `default_port` si falta o está vacío,
/// y rechaza valores que no sean un `u16` válido o que sean `0`.
pub fn parsear_puerto_servidor(puerto_str: Option<&str>, default_port: u16) -> Result<u16, String> {
    let texto = match puerto_str.map(str::trim) {
        None | Some("") => return Ok(default_port),
        Some(t) => t,
    };
    match texto.parse::<u16>() {
        Ok(0) => Err("El puerto 0 no es válido para el servidor.".to_string()),
        Ok(p) => Ok(p),
        Err(_) => Err(format!(
            "El puerto '{texto}' no es un número entre 1 y 65535."
        )),
    }
}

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

pub fn validar_secreto_jwt(secreto: &str) -> Result<(), String> {
    if secreto.trim().len() < 32 {
        return Err(
            "JWT_SECRET debe contener al menos 32 bytes sin contar espacios externos.".to_string(),
        );
    }
    Ok(())
}

pub fn parsear_vigencia_jwt(valor: Option<&str>) -> Result<i64, String> {
    let Some(texto) = valor else {
        return Ok(60);
    };
    let minutos = texto
        .trim()
        .parse::<i64>()
        .map_err(|_| "JWT_EXPIRACION_MINUTOS debe ser un entero positivo.".to_string())?;
    if minutos <= 0 {
        return Err("JWT_EXPIRACION_MINUTOS debe ser mayor que cero.".to_string());
    }
    Ok(minutos)
}

impl Config {
    /// Carga la configuración del servidor leyendo variables de entorno.
    /// Si existe un archivo `.env`, se carga automáticamente.
    pub fn desde_entorno() -> Self {
        dotenvy::dotenv().ok();

        let server_host = env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        // SERVER_PORT tiene prioridad; si no existe se usa PORT (lo inyecta Render) y, al final, 3000.
        let puerto_entorno = env::var("SERVER_PORT")
            .ok()
            .filter(|p| !p.trim().is_empty())
            .or_else(|| env::var("PORT").ok());
        let server_port = parsear_puerto_servidor(puerto_entorno.as_deref(), 3000)
            .unwrap_or_else(|e| panic!("Configuración de puerto inválida: {e}"));

        let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| "server_cc.db".to_string());

        // Secreto para firma de tokens JWT (RES-07, Entrega 5 §2.2).
        // JWT_SECRET es obligatorio: si no está definido, el arranque debe fallar inmediatamente.
        let jwt_secret = env::var("JWT_SECRET").expect(
            "La variable de entorno JWT_SECRET es obligatoria para iniciar el servidor. \
             Configure JWT_SECRET con una clave segura de al menos 32 caracteres.",
        );

        validar_secreto_jwt(&jwt_secret)
            .unwrap_or_else(|error| panic!("Configuración JWT inválida: {error}"));

        let vigencia = env::var("JWT_EXPIRACION_MINUTOS").ok();
        let jwt_expiracion_minutos = parsear_vigencia_jwt(vigencia.as_deref())
            .unwrap_or_else(|error| panic!("Configuración JWT inválida: {error}"));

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

#[cfg(test)]
mod tests {
    use super::parsear_puerto_servidor;

    #[test]
    fn puerto_ausente_o_vacio_usa_el_valor_por_defecto() {
        assert_eq!(parsear_puerto_servidor(None, 3000), Ok(3000));
        assert_eq!(parsear_puerto_servidor(Some("  "), 3000), Ok(3000));
    }

    #[test]
    fn puerto_valido_se_interpreta() {
        assert_eq!(parsear_puerto_servidor(Some("10000"), 3000), Ok(10000));
        assert_eq!(parsear_puerto_servidor(Some(" 8080 "), 3000), Ok(8080));
    }

    #[test]
    fn puerto_cero_o_invalido_se_rechaza() {
        assert!(parsear_puerto_servidor(Some("0"), 3000).is_err());
        assert!(parsear_puerto_servidor(Some("abc"), 3000).is_err());
        assert!(parsear_puerto_servidor(Some("70000"), 3000).is_err());
    }
}

#[cfg(test)]
mod jwt_config_tests {
    use super::{parsear_vigencia_jwt, validar_secreto_jwt};

    #[test]
    fn secreto_rechaza_vacios_y_cortos() {
        for secreto in ["", "   ", "clave-inventada-corta"] {
            assert!(validar_secreto_jwt(secreto).is_err());
        }
        assert!(validar_secreto_jwt(&"x".repeat(31)).is_err());
        assert!(validar_secreto_jwt(&"x".repeat(32)).is_ok());
    }

    #[test]
    fn vigencia_ausente_usa_sesenta_y_acepta_positivos() {
        assert_eq!(parsear_vigencia_jwt(None), Ok(60));
        assert_eq!(parsear_vigencia_jwt(Some(" 30 ")), Ok(30));
    }

    #[test]
    fn vigencia_invalida_no_se_sustituye_silenciosamente() {
        for valor in ["", " ", "texto", "0", "-1", "1.5"] {
            assert!(parsear_vigencia_jwt(Some(valor)).is_err());
        }
    }
}
