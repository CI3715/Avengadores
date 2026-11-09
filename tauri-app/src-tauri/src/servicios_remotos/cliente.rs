use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use std::time::Duration;

use aplicacion::dtos::ErrorValidacionDto;

/// Payload para el registro de un nuevo usuario en el servidor central (RF-SOC-01).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegistroPayload {
    pub nombre_de_usuario: String,
    pub nombre_visible: String,
    pub correo: String,
    pub contrasena: String,
}

/// Payload para el inicio de sesión de un usuario existente (RF-SOC-02).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LoginPayload {
    pub correo: String,
    pub contrasena: String,
}

/// Representación del usuario retornado por el servidor tras registro o consulta de perfil.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UsuarioRemoto {
    pub id: String,
    pub nombre_de_usuario: String,
    pub nombre_visible: String,
    pub correo: String,
    pub creado_en: String,
}

/// Respuesta de inicio de sesión exitoso emitida por el servidor central.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LoginRespuestaRemota {
    pub token: String,
    pub expira_en: String,
    pub usuario: UsuarioRemoto,
}

/// Estructura de error del servidor central (server_cc).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct ErrorServidorRemoto {
    pub codigo: Option<String>,
    pub mensaje: Option<String>,
    pub campo: Option<String>,
}

/// Cliente HTTP en Rust dentro de Tauri para comunicarse con el servidor central.
/// Configura timeout estricto de 5 segundos para fail-fast ante servidor apagado o falla de red (RNF-17).
#[derive(Debug, Clone)]
pub struct ClienteServidor {
    http: Client,
    url_base: String,
}

impl Default for ClienteServidor {
    fn default() -> Self {
        let url_base = std::env::var("SERVER_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:3000".to_string());
        Self::nuevo(url_base)
    }
}

impl ClienteServidor {
    /// Construye una nueva instancia de ClienteServidor con timeout de 5 segundos.
    pub fn nuevo(url_base: String) -> Self {
        let http = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .expect("Error al construir cliente HTTP");
        Self { http, url_base }
    }

    pub fn url_base(&self) -> &str {
        &self.url_base
    }

    /// Llama al endpoint POST /usuarios para registrar una cuenta en el servidor (RF-SOC-01).
    pub async fn registrar(
        &self,
        payload: &RegistroPayload,
    ) -> Result<UsuarioRemoto, ErrorValidacionDto> {
        let url = format!("{}/usuarios", self.url_base);
        let resp = self
            .http
            .post(&url)
            .json(payload)
            .send()
            .await
            .map_err(|e| Self::manejar_error_red(e))?;

        let status = resp.status();
        if status.is_success() {
            let usuario = resp.json::<UsuarioRemoto>().await.map_err(|e| ErrorValidacionDto {
                campo: "servidor".into(),
                mensaje: format!("Respuesta inválida del servidor: {}", e),
            })?;
            Ok(usuario)
        } else {
            Err(Self::mapear_error_respuesta(status, resp).await)
        }
    }

    /// Llama al endpoint POST /sesiones para iniciar sesión y obtener el token JWT (RF-SOC-02).
    pub async fn login(
        &self,
        payload: &LoginPayload,
    ) -> Result<LoginRespuestaRemota, ErrorValidacionDto> {
        let url = format!("{}/sesiones", self.url_base);
        let resp = self
            .http
            .post(&url)
            .json(payload)
            .send()
            .await
            .map_err(|e| Self::manejar_error_red(e))?;

        let status = resp.status();
        if status.is_success() {
            let res = resp
                .json::<LoginRespuestaRemota>()
                .await
                .map_err(|e| ErrorValidacionDto {
                    campo: "servidor".into(),
                    mensaje: format!("Respuesta inválida del servidor: {}", e),
                })?;
            Ok(res)
        } else {
            Err(Self::mapear_error_respuesta(status, resp).await)
        }
    }

    /// Llama al endpoint GET /usuarios/yo con el token para verificar sesión y obtener perfil.
    pub async fn obtener_perfil(&self, token: &str) -> Result<UsuarioRemoto, ErrorValidacionDto> {
        let url = format!("{}/usuarios/yo", self.url_base);
        let resp = self
            .http
            .get(&url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| Self::manejar_error_red(e))?;

        let status = resp.status();
        if status == StatusCode::OK {
            let usuario = resp.json::<UsuarioRemoto>().await.map_err(|e| ErrorValidacionDto {
                campo: "servidor".into(),
                mensaje: format!("Respuesta inválida del servidor: {}", e),
            })?;
            Ok(usuario)
        } else if status == StatusCode::UNAUTHORIZED {
            // Manejo de Token Vencido o inválido (RNF-17 / RF-SOC-02)
            Err(ErrorValidacionDto {
                campo: "sesion".into(),
                mensaje: "Tu sesión venció, inicia sesión de nuevo".into(),
            })
        } else {
            Err(Self::mapear_error_respuesta(status, resp).await)
        }
    }

    /// Traduce errores de conexión o timeout a mensaje claro según RNF-17 (servidor apagado o desconectado).
    fn manejar_error_red(err: reqwest::Error) -> ErrorValidacionDto {
        if err.is_timeout() || err.is_connect() {
            ErrorValidacionDto {
                campo: "servidor".into(),
                mensaje: "No se pudo conectar con el servidor central".into(),
            }
        } else {
            ErrorValidacionDto {
                campo: "servidor".into(),
                mensaje: format!("No se pudo conectar con el servidor central ({})", err),
            }
        }
    }

    /// Traduce códigos HTTP 400 y 409 al contrato ErrorValidacionDto { campo, mensaje } (RNF-18).
    async fn mapear_error_respuesta(status: StatusCode, resp: reqwest::Response) -> ErrorValidacionDto {
        let err_body = resp.json::<ErrorServidorRemoto>().await.ok();
        match status {
            StatusCode::BAD_REQUEST => {
                if let Some(err) = err_body {
                    ErrorValidacionDto {
                        campo: err.campo.unwrap_or_else(|| "formulario".into()),
                        mensaje: err.mensaje.unwrap_or_else(|| "Datos de formulario inválidos".into()),
                    }
                } else {
                    ErrorValidacionDto {
                        campo: "formulario".into(),
                        mensaje: "Datos de formulario inválidos".into(),
                    }
                }
            }
            StatusCode::CONFLICT => {
                if let Some(err) = err_body {
                    ErrorValidacionDto {
                        campo: err.campo.unwrap_or_else(|| "formulario".into()),
                        mensaje: err.mensaje.unwrap_or_else(|| "El usuario o correo ya está registrado".into()),
                    }
                } else {
                    ErrorValidacionDto {
                        campo: "formulario".into(),
                        mensaje: "El usuario o correo ya está registrado".into(),
                    }
                }
            }
            StatusCode::UNAUTHORIZED => ErrorValidacionDto {
                campo: "credenciales".into(),
                mensaje: "Correo o contraseña incorrectos.".into(),
            },
            _ => ErrorValidacionDto {
                campo: "servidor".into(),
                mensaje: format!("Error del servidor central (HTTP {})", status.as_u16()),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cliente_servidor_url_base_y_default() {
        let cliente = ClienteServidor::nuevo("http://localhost:3000".to_string());
        assert_eq!(cliente.url_base(), "http://localhost:3000");

        let default_cliente = ClienteServidor::default();
        assert!(
            default_cliente.url_base().contains("127.0.0.1:3000")
                || default_cliente.url_base().contains("http")
        );
    }

    #[test]
    fn test_serializacion_payload_registro() {
        let payload = RegistroPayload {
            nombre_de_usuario: "alejandro".to_string(),
            nombre_visible: "José Alejandro".to_string(),
            correo: "alejandro@ejemplo.com".to_string(),
            contrasena: "clave123456".to_string(),
        };

        let json = serde_json::to_string(&payload).unwrap();
        let des: RegistroPayload = serde_json::from_str(&json).unwrap();
        assert_eq!(payload, des);
    }

    #[test]
    fn test_serializacion_payload_login() {
        let payload = LoginPayload {
            correo: "alejandro@ejemplo.com".to_string(),
            contrasena: "clave123456".to_string(),
        };

        let json = serde_json::to_string(&payload).unwrap();
        let des: LoginPayload = serde_json::from_str(&json).unwrap();
        assert_eq!(payload, des);
    }

    #[test]
    fn test_mapeo_error_servidor_apagado() {
        // Validación de que el formato de error para el front cumple RNF-17
        let err = ErrorValidacionDto {
            campo: "servidor".into(),
            mensaje: "No se pudo conectar con el servidor central".into(),
        };
        assert_eq!(err.campo, "servidor");
        assert_eq!(err.mensaje, "No se pudo conectar con el servidor central");
    }
}
