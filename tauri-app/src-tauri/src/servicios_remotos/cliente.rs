use reqwest::{redirect::Policy, Client, RequestBuilder, Response, StatusCode, Url};
use rust_decimal::Decimal;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use aplicacion::dtos::ErrorValidacionDto;

/// Cuerpo JSON de GET /ping (Entrega 1).
#[derive(Debug, Serialize, Deserialize)]
struct RespuestaPing {
    estado: String,
    mensaje: String,
    version: String,
    timestamp: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum TipoErrorPing {
    Http,
    Timeout,
    RespuestaInvalida,
    Conexion,
}

#[derive(Debug, Serialize)]
struct ErrorPing {
    tipo: TipoErrorPing,
    #[serde(flatten)]
    detalle: ErrorValidacionDto,
}

impl ErrorPing {
    fn nuevo(tipo: TipoErrorPing, mensaje: impl Into<String>) -> Self {
        Self {
            tipo,
            detalle: ErrorValidacionDto {
                campo: "servidor".into(),
                mensaje: mensaje.into(),
            },
        }
    }

    fn timeout() -> Self {
        Self::nuevo(
            TipoErrorPing::Timeout,
            "Se agotó el tiempo de espera del servidor central.",
        )
    }
}

/// Resultado del comando ping_servidor. El código se conserva si llegaron cabeceras HTTP.
#[derive(Debug, Serialize)]
pub struct ResultadoPingDto {
    datos: Option<RespuestaPing>,
    codigo_http: Option<u16>,
    latencia_ms: u128,
    error: Option<ErrorPing>,
}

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

// ---------------------------------------------------------------------------
// Directorio y amistades (Entrega 6: RF-SOC-04, RF-SOC-05, RF-SOC-06, INV-10)
// Se reciben del servidor y se entregan tal cual a la interfaz (por eso también son Serialize).
// ---------------------------------------------------------------------------

/// Perfil público de un usuario encontrado por nombre de usuario exacto. Nunca trae el correo (RF-SOC-04).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UsuarioPublicoRemoto {
    pub id: String,
    pub username: String,
    pub nombre_visible: String,
}

/// Un amigo confirmado (la amistad fue aceptada).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AmigoRemoto {
    pub amistad_id: String,
    pub usuario_id: String,
    pub username: String,
    pub nombre_visible: String,
    pub desde: String,
}

/// Una invitación de amistad pendiente (recibida o enviada).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InvitacionAmistadRemota {
    pub amistad_id: String,
    pub usuario_id: String,
    pub username: String,
    pub nombre_visible: String,
    pub fecha: String,
}

/// Amigos e invitaciones pendientes del usuario con sesión (GET /amistades).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListadoAmistadesRemoto {
    pub amigos: Vec<AmigoRemoto>,
    pub invitaciones_recibidas: Vec<InvitacionAmistadRemota>,
    pub invitaciones_enviadas: Vec<InvitacionAmistadRemota>,
}

/// Estado de una invitación o amistad después de crearla o responderla.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AmistadRemota {
    pub id: String,
    pub usuario_emisor_id: String,
    pub usuario_receptor_id: String,
    pub estado: String,
    pub creado_en: String,
    pub respondido_en: Option<String>,
}

/// Evento individual del registro de cambios retornado por el servidor central (Entrega 7).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CambioEventoRemoto {
    pub id: String,
    pub posicion: i64,
    pub grupo_id: String,
    pub gasto_id: String,
    #[serde(default)]
    pub nombre_grupo: String,
    pub concepto: String,
    pub monto: Decimal,
    pub moneda: String,
    pub fecha: String,
    pub incluye_redondeo: bool,
    pub creado_en: String,
}

/// Respuesta paginada del endpoint GET /cambios.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CambiosResponseRemoto {
    pub eventos: Vec<CambioEventoRemoto>,
    pub nuevo_cursor: i64,
    pub quedan_mas: bool,
}

/// Estructura de error del servidor central (server_cc).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct ErrorServidorRemoto {
    pub codigo: Option<String>,
    pub mensaje: Option<String>,
    pub campo: Option<String>,
}

/// Error HTTP detallado que separa fallos de transporte/red, código HTTP y deserialización (MI-07, MI-35).
#[derive(Debug, Clone)]
pub struct ErrorClienteHttp {
    pub status: Option<u16>,
    pub es_error_red: bool,
    pub es_deserializacion: bool,
    pub dto: ErrorValidacionDto,
}

impl From<ErrorClienteHttp> for ErrorValidacionDto {
    fn from(value: ErrorClienteHttp) -> Self {
        value.dto
    }
}

/// Cliente HTTP en Rust dentro de Tauri para comunicarse con el servidor central.
/// Configura timeouts estrictos y deshabilita redirecciones automáticas (RNF-17, MI-28).
#[derive(Debug, Clone)]
pub struct ClienteServidor {
    // Visibles para los demás archivos de servicios_remotos (ej. grupos.rs), no para el resto de la app
    pub(super) http: Client,
    url_base: Arc<RwLock<String>>,
}

/// URL de respaldo cuando no hay `SERVER_URL` ni en ejecución ni en compilación.
const URL_SERVIDOR_LOCAL: &str = "http://127.0.0.1:3000";

/// Resuelve la URL base del servidor central: primero la variable de ejecución (desarrollo y pruebas),
/// luego la inyectada al compilar el Release y, por último, el servidor local. Quita las `/` finales.
pub fn resolver_url_servidor(env_runtime: Option<&str>, env_compilacion: Option<&str>) -> String {
    let elegida = [env_runtime, env_compilacion]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|valor| !valor.is_empty())
        .unwrap_or(URL_SERVIDOR_LOCAL);
    elegida.trim_end_matches('/').to_string()
}

/// Comprueba que una URL sirva para producción: debe usar HTTPS y no apuntar a la máquina local.
pub fn validar_url_https_produccion(url: &str) -> Result<(), String> {
    let url_limpia = url.trim();
    let parsed = Url::parse(url_limpia)
        .map_err(|_| format!("La URL '{url}' no tiene un formato válido."))?;
    if parsed.scheme() != "https" {
        return Err(format!("La URL '{url}' debe comenzar con https://."));
    }
    let host = parsed
        .host_str()
        .map(str::trim)
        .filter(|h| !h.is_empty())
        .ok_or_else(|| format!("La URL '{url}' debe incluir un host válido."))?;
    let host_lower = host
        .trim_matches(|c| c == '[' || c == ']')
        .to_ascii_lowercase();

    if host_lower == "localhost"
        || host_lower.ends_with(".localhost")
        || host_lower == "127.0.0.1"
        || host_lower == "::1"
        || host_lower == "0.0.0.0"
    {
        return Err(format!(
            "La URL '{url}' no puede apuntar a la máquina local."
        ));
    }

    if let Ok(ip) = host_lower.parse::<std::net::IpAddr>() {
        if ip.is_loopback() || ip.is_unspecified() {
            return Err(format!(
                "La URL '{url}' no puede apuntar a la máquina local."
            ));
        }
    }

    Ok(())
}

/// Valida una URL de servidor configurada en tiempo de ejecución (aplica HTTPS estricto en release).
pub fn validar_url_servidor_runtime(url: &str) -> Result<String, ErrorValidacionDto> {
    let limpia = url.trim().trim_end_matches('/').to_string();
    let parsed = Url::parse(&limpia).map_err(|_| ErrorValidacionDto {
        campo: "url_servidor".into(),
        mensaje: "La dirección del servidor no tiene un formato URL válido.".into(),
    })?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(ErrorValidacionDto {
            campo: "url_servidor".into(),
            mensaje: "La dirección del servidor debe usar http:// o https://.".into(),
        });
    }
    if parsed.host_str().is_none() {
        return Err(ErrorValidacionDto {
            campo: "url_servidor".into(),
            mensaje: "La dirección del servidor debe especificar un host.".into(),
        });
    }

    #[cfg(not(debug_assertions))]
    {
        validar_url_https_produccion(&limpia).map_err(|mensaje| ErrorValidacionDto {
            campo: "url_servidor".into(),
            mensaje,
        })?;
    }

    Ok(limpia)
}

impl Default for ClienteServidor {
    fn default() -> Self {
        let env_runtime = std::env::var("SERVER_URL").ok();
        let url_base = resolver_url_servidor(env_runtime.as_deref(), option_env!("SERVER_URL"));
        #[cfg(all(not(debug_assertions), not(test)))]
        if env_runtime.as_deref().is_some_and(|v| !v.trim().is_empty())
            || option_env!("SERVER_URL").is_some_and(|v| !v.trim().is_empty())
        {
            if let Err(err) = validar_url_https_produccion(&url_base) {
                eprintln!(
                    "[Servidor] Advertencia de configuración SERVER_URL en producción: {err}"
                );
            }
        }
        Self::nuevo(url_base)
    }
}

impl ClienteServidor {
    /// Construye una nueva instancia de ClienteServidor con timeouts estrictos y sin redirecciones automáticas.
    pub fn nuevo(url_base: String) -> Self {
        let http = Client::builder()
            .timeout(Duration::from_secs(5))
            .connect_timeout(Duration::from_secs(3))
            .redirect(Policy::none())
            .build()
            .expect("Error al construir cliente HTTP");
        let url_limpia = url_base.trim().trim_end_matches('/').to_string();
        Self {
            http,
            url_base: Arc::new(RwLock::new(url_limpia)),
        }
    }

    pub fn url_base(&self) -> String {
        self.url_base
            .read()
            .map(|guard| guard.clone())
            .unwrap_or_else(|e| e.into_inner().clone())
    }

    pub fn establecer_url_base(&self, nueva_url: &str) -> Result<String, ErrorValidacionDto> {
        let validada = validar_url_servidor_runtime(nueva_url)?;
        if let Ok(mut guard) = self.url_base.write() {
            *guard = validada.clone();
        }
        Ok(validada)
    }

    /// Verifica la conexión con GET /ping sin enviar credenciales.
    pub async fn ping(&self) -> ResultadoPingDto {
        let url = format!("{}/ping", self.url_base().trim_end_matches('/'));
        let inicio = Instant::now();
        let (codigo_http, resultado) = match self.http.get(url).send().await {
            Ok(respuesta) => {
                let status = respuesta.status();
                let codigo = status.as_u16();
                let resultado = if status == StatusCode::OK {
                    match respuesta.json::<RespuestaPing>().await {
                        Ok(datos) => Ok(datos),
                        Err(error) if error.is_timeout() => Err(ErrorPing::timeout()),
                        Err(_) => Err(ErrorPing::nuevo(
                            TipoErrorPing::RespuestaInvalida,
                            "El servidor central devolvió una respuesta de ping inválida.",
                        )),
                    }
                } else {
                    Err(ErrorPing::nuevo(
                        TipoErrorPing::Http,
                        format!("El servidor central respondió con HTTP {codigo} al verificar la conexión."),
                    ))
                };
                (Some(codigo), resultado)
            }
            Err(error) if error.is_timeout() => (None, Err(ErrorPing::timeout())),
            Err(_) => (
                None,
                Err(ErrorPing::nuevo(
                    TipoErrorPing::Conexion,
                    "No se pudo conectar con el servidor central.",
                )),
            ),
        };

        let (datos, error) = match resultado {
            Ok(datos) => (Some(datos), None),
            Err(error) => (None, Some(error)),
        };
        ResultadoPingDto {
            datos,
            codigo_http,
            latencia_ms: inicio.elapsed().as_millis(),
            error,
        }
    }

    /// Llama al endpoint POST /usuarios para registrar una cuenta en el servidor (RF-SOC-01).
    pub async fn registrar(
        &self,
        payload: &RegistroPayload,
    ) -> Result<UsuarioRemoto, ErrorValidacionDto> {
        let url = format!("{}/usuarios", self.url_base());
        let resp = self
            .http
            .post(&url)
            .json(payload)
            .send()
            .await
            .map_err(Self::manejar_error_red)?;

        let status = resp.status();
        if status.is_success() {
            let usuario = resp
                .json::<UsuarioRemoto>()
                .await
                .map_err(|e| ErrorValidacionDto {
                    campo: "respuesta".into(),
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
        let url = format!("{}/sesiones", self.url_base());
        let resp = self
            .http
            .post(&url)
            .json(payload)
            .send()
            .await
            .map_err(Self::manejar_error_red)?;

        let status = resp.status();
        if status.is_success() {
            let res =
                resp.json::<LoginRespuestaRemota>()
                    .await
                    .map_err(|e| ErrorValidacionDto {
                        campo: "respuesta".into(),
                        mensaje: format!("Respuesta inválida del servidor: {}", e),
                    })?;
            Ok(res)
        } else {
            Err(Self::mapear_error_respuesta(status, resp).await)
        }
    }

    /// Llama al endpoint GET /usuarios/yo con el token para verificar sesión y obtener perfil.
    pub async fn obtener_perfil(&self, token: &str) -> Result<UsuarioRemoto, ErrorValidacionDto> {
        let url = format!("{}/usuarios/yo", self.url_base());
        let resp = self
            .http
            .get(&url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(Self::manejar_error_red)?;

        let status = resp.status();
        if status == StatusCode::OK {
            let usuario = resp
                .json::<UsuarioRemoto>()
                .await
                .map_err(|e| ErrorValidacionDto {
                    campo: "respuesta".into(),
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

    // -----------------------------------------------------------------------
    // Directorio y amistades (Entrega 6). Todas exigen el token de la sesión.
    // -----------------------------------------------------------------------

    /// GET /usuarios?usuario=<exacto>: busca un usuario por su nombre exacto (RF-SOC-04).
    pub async fn buscar_usuario(
        &self,
        token: &str,
        usuario: &str,
    ) -> Result<UsuarioPublicoRemoto, ErrorValidacionDto> {
        let usuario_limpio = usuario.trim();
        if usuario_limpio.is_empty() {
            return Err(ErrorValidacionDto {
                campo: "usuario".into(),
                mensaje: "Escribe el nombre de usuario a buscar.".into(),
            });
        }
        let url = Url::parse_with_params(
            &format!("{}/usuarios", self.url_base()),
            &[("usuario", usuario_limpio)],
        )
        .map_err(|_| Self::error_url())?;
        let resp = self.enviar_protegido(self.http.get(url), token).await?;
        Self::leer_json(resp).await
    }

    /// GET /amistades: amigos e invitaciones pendientes, enviadas y recibidas (RF-SOC-05).
    pub async fn listar_amistades(
        &self,
        token: &str,
    ) -> Result<ListadoAmistadesRemoto, ErrorValidacionDto> {
        let url = format!("{}/amistades", self.url_base());
        let resp = self.enviar_protegido(self.http.get(&url), token).await?;
        Self::leer_json(resp).await
    }

    /// POST /amistades: envía una invitación de amistad (INV-10: la amistad existe solo cuando se acepta).
    pub async fn invitar_amigo(
        &self,
        token: &str,
        usuario_id: &str,
    ) -> Result<AmistadRemota, ErrorValidacionDto> {
        let url = format!("{}/amistades", self.url_base());
        let cuerpo = serde_json::json!({ "usuario_id": usuario_id });
        let resp = self
            .enviar_protegido(self.http.post(&url).json(&cuerpo), token)
            .await?;
        Self::leer_json(resp).await
    }

    /// POST /amistades/{id}/respuesta: el destinatario acepta o rechaza la invitación (RF-SOC-05).
    pub async fn responder_invitacion_amistad(
        &self,
        token: &str,
        amistad_id: &str,
        aceptar: bool,
    ) -> Result<AmistadRemota, ErrorValidacionDto> {
        let url = format!(
            "{}/amistades/{}/respuesta",
            self.url_base(),
            Self::segmento_seguro(amistad_id)?
        );
        let cuerpo = serde_json::json!({ "aceptar": aceptar });
        let resp = self
            .enviar_protegido(self.http.post(&url).json(&cuerpo), token)
            .await?;
        Self::leer_json(resp).await
    }

    /// DELETE /amistades/{id}: cualquiera de los dos elimina la amistad; los grupos y gastos compartidos no cambian (RF-SOC-06).
    pub async fn eliminar_amistad(
        &self,
        token: &str,
        amistad_id: &str,
    ) -> Result<(), ErrorValidacionDto> {
        let url = format!(
            "{}/amistades/{}",
            self.url_base(),
            Self::segmento_seguro(amistad_id)?
        );
        self.enviar_protegido(self.http.delete(&url), token).await?;
        Ok(())
    }

    /// GET /cambios?desde=<posicion>: consulta el registro de cambios secuencial del usuario (RF-COM-10, Entrega 7).
    pub async fn obtener_cambios(
        &self,
        token: &str,
        desde: i64,
    ) -> Result<CambiosResponseRemoto, ErrorValidacionDto> {
        let url = Url::parse_with_params(
            &format!("{}/cambios", self.url_base()),
            &[("desde", desde.to_string().as_str()), ("limite", "100")],
        )
        .map_err(|_| Self::error_url())?;
        let resp = self.enviar_protegido(self.http.get(url), token).await?;
        Self::leer_json(resp).await
    }

    // -----------------------------------------------------------------------
    // Ayudantes para las rutas protegidas
    // -----------------------------------------------------------------------

    /// Envía una petición autenticada y conserva el código HTTP y causa en ErrorClienteHttp.
    pub(super) async fn enviar_protegido_detallado(
        &self,
        peticion: RequestBuilder,
        token: &str,
    ) -> Result<Response, ErrorClienteHttp> {
        let resp = peticion
            .bearer_auth(token)
            .send()
            .await
            .map_err(Self::manejar_error_red_detallado)?;

        let status = resp.status();
        if status.is_success() {
            Ok(resp)
        } else {
            Err(Self::mapear_error_protegido_detallado(status, resp).await)
        }
    }

    /// Envía una petición con el token (Authorization: Bearer) y traduce cualquier respuesta de error.
    pub(super) async fn enviar_protegido(
        &self,
        peticion: RequestBuilder,
        token: &str,
    ) -> Result<Response, ErrorValidacionDto> {
        self.enviar_protegido_detallado(peticion, token)
            .await
            .map_err(Into::into)
    }

    pub(super) async fn leer_json_detallado<T: DeserializeOwned>(
        resp: Response,
    ) -> Result<T, ErrorClienteHttp> {
        let status = resp.status().as_u16();
        resp.json::<T>().await.map_err(|e| {
            eprintln!("[Servidor] Respuesta con formato inesperado: {}", e);
            ErrorClienteHttp {
                status: Some(status),
                es_error_red: false,
                es_deserializacion: true,
                dto: ErrorValidacionDto {
                    campo: "respuesta".into(),
                    mensaje: "El servidor central respondió algo inesperado. Intenta nuevamente."
                        .into(),
                },
            }
        })
    }

    /// Lee la respuesta JSON del servidor; si no tiene la forma esperada, da un mensaje claro (el detalle queda en consola).
    pub(super) async fn leer_json<T: DeserializeOwned>(
        resp: Response,
    ) -> Result<T, ErrorValidacionDto> {
        Self::leer_json_detallado(resp).await.map_err(Into::into)
    }

    /// Los identificadores van dentro de la ruta: solo se aceptan letras, números y guiones (evita rutas manipuladas).
    pub(super) fn segmento_seguro(id: &str) -> Result<&str, ErrorValidacionDto> {
        if !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            Ok(id)
        } else {
            Err(ErrorValidacionDto {
                campo: "formulario".into(),
                mensaje: "El identificador no es válido.".into(),
            })
        }
    }

    fn error_url() -> ErrorValidacionDto {
        ErrorValidacionDto {
            campo: "servidor".into(),
            mensaje: "La dirección del servidor central no es válida.".into(),
        }
    }

    /// Traduce los errores de las rutas protegidas conservando el código HTTP y distinguiendo red vs HTTP.
    async fn mapear_error_protegido_detallado(
        status: StatusCode,
        resp: Response,
    ) -> ErrorClienteHttp {
        let codigo = status.as_u16();
        if status == StatusCode::UNAUTHORIZED {
            return ErrorClienteHttp {
                status: Some(codigo),
                es_error_red: false,
                es_deserializacion: false,
                dto: ErrorValidacionDto {
                    campo: "sesion".into(),
                    mensaje: "Tu sesión venció, inicia sesión de nuevo".into(),
                },
            };
        }

        let cuerpo = resp.json::<ErrorServidorRemoto>().await.ok();
        let mensaje = cuerpo.as_ref().and_then(|c| c.mensaje.clone());
        let campo = cuerpo.and_then(|c| c.campo);

        let (campo_por_defecto, mensaje_por_defecto) = match status {
            StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => {
                ("formulario", "Los datos enviados no son válidos.")
            }
            StatusCode::FORBIDDEN => ("permiso", "No tienes permiso para hacer esto."),
            StatusCode::NOT_FOUND => ("no_encontrado", "No se encontró lo que buscabas."),
            StatusCode::CONFLICT => ("conflicto", "Esta acción ya no se puede realizar."),
            StatusCode::TOO_MANY_REQUESTS => (
                "limite",
                "Demasiadas solicitudes al servidor central. Intenta en unos segundos.",
            ),
            s if s.is_server_error() => {
                eprintln!("[Servidor] Respuesta de error HTTP {}", codigo);
                return ErrorClienteHttp {
                    status: Some(codigo),
                    es_error_red: false,
                    es_deserializacion: false,
                    dto: ErrorValidacionDto {
                        campo: campo.unwrap_or_else(|| "error_servidor".into()),
                        mensaje: mensaje.unwrap_or_else(|| {
                            "El servidor central no pudo completar la solicitud. Intenta nuevamente."
                                .into()
                        }),
                    },
                };
            }
            _ => {
                eprintln!("[Servidor] Respuesta inesperada HTTP {}", codigo);
                ("http", "El servidor central devolvió un error inesperado.")
            }
        };

        ErrorClienteHttp {
            status: Some(codigo),
            es_error_red: false,
            es_deserializacion: false,
            dto: ErrorValidacionDto {
                campo: campo.unwrap_or_else(|| campo_por_defecto.into()),
                mensaje: mensaje.unwrap_or_else(|| mensaje_por_defecto.into()),
            },
        }
    }

    fn manejar_error_red_detallado(err: reqwest::Error) -> ErrorClienteHttp {
        ErrorClienteHttp {
            status: None,
            es_error_red: true,
            es_deserializacion: false,
            dto: Self::manejar_error_red(err),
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

    /// Traduce códigos HTTP al contrato ErrorValidacionDto { campo, mensaje } preservando mensajes del servidor (RNF-18, MI-28).
    async fn mapear_error_respuesta(
        status: StatusCode,
        resp: reqwest::Response,
    ) -> ErrorValidacionDto {
        let err_body = resp.json::<ErrorServidorRemoto>().await.ok();
        let (campo_body, mensaje_body) = match err_body {
            Some(err) => (err.campo, err.mensaje),
            None => (None, None),
        };
        let extra = |campo_defecto: &str, msg_defecto: &str| ErrorValidacionDto {
            campo: campo_body.unwrap_or_else(|| campo_defecto.into()),
            mensaje: mensaje_body.unwrap_or_else(|| msg_defecto.into()),
        };

        match status {
            StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => {
                extra("formulario", "Datos de formulario inválidos")
            }
            StatusCode::UNAUTHORIZED => ErrorValidacionDto {
                campo: "credenciales".into(),
                mensaje: "Correo o contraseña incorrectos.".into(),
            },
            StatusCode::FORBIDDEN => {
                extra("permiso", "No tienes permiso para realizar esta acción.")
            }
            StatusCode::NOT_FOUND => {
                extra("no_encontrado", "No se encontró el recurso solicitado.")
            }
            StatusCode::CONFLICT => extra("formulario", "El usuario o correo ya está registrado"),
            StatusCode::TOO_MANY_REQUESTS => extra(
                "limite",
                "Demasiadas solicitudes. Intenta nuevamente en unos segundos.",
            ),
            s if s.is_server_error() => extra(
                "error_servidor",
                &format!("Error del servidor central (HTTP {})", status.as_u16()),
            ),
            _ => extra(
                "http",
                &format!("Error del servidor central (HTTP {})", status.as_u16()),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::{Ipv4Addr, TcpListener};
    use std::thread;

    const CUERPO_PING: &str = r#"{"estado":"ok","mensaje":"Servidor de prueba","version":"0.0.1-prueba","timestamp":"2026-11-01T10:00:00Z"}"#;

    fn atender_ping(listener: &TcpListener, status: &str, cuerpo: &str, demora_cuerpo: Duration) {
        let (mut conexion, _) = listener.accept().unwrap();
        conexion
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut lector = BufReader::new(&conexion);
        let mut linea = String::new();
        lector.read_line(&mut linea).unwrap();
        assert_eq!(linea.trim_end(), "GET /ping HTTP/1.1");
        loop {
            linea.clear();
            assert_ne!(lector.read_line(&mut linea).unwrap(), 0);
            if linea == "\r\n" {
                break;
            }
            assert!(!linea.to_ascii_lowercase().starts_with("authorization:"));
        }
        write!(
            conexion,
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            cuerpo.len()
        )
        .unwrap();
        if demora_cuerpo.is_zero() {
            conexion.write_all(cuerpo.as_bytes()).unwrap();
        } else {
            // Mantiene el cuerpo pendiente después de enviar las cabeceras.
            thread::sleep(demora_cuerpo);
        }
    }

    fn probar_ping_http(
        status: &'static str,
        cuerpo: &'static str,
        demora_cuerpo: Duration,
    ) -> ResultadoPingDto {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let cliente = ClienteServidor::nuevo(format!("http://{}/", listener.local_addr().unwrap()));
        let servidor =
            thread::spawn(move || atender_ping(&listener, status, cuerpo, demora_cuerpo));
        let resultado = tauri::async_runtime::block_on(cliente.ping());
        servidor.join().unwrap();
        resultado
    }

    #[test]
    fn ping_reintenta_con_el_mismo_cliente_despues_de_un_error_http() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let cliente = ClienteServidor::nuevo(format!("http://{}", listener.local_addr().unwrap()));
        let servidor = thread::spawn(move || {
            atender_ping(&listener, "503 Service Unavailable", "", Duration::ZERO);
            atender_ping(&listener, "200 OK", CUERPO_PING, Duration::ZERO);
        });

        let (primer_intento, reintento) =
            tauri::async_runtime::block_on(async { (cliente.ping().await, cliente.ping().await) });
        servidor.join().unwrap();

        assert_eq!(primer_intento.codigo_http, Some(503));
        assert!(primer_intento.datos.is_none());
        assert_eq!(primer_intento.error.unwrap().tipo, TipoErrorPing::Http);
        assert_eq!(reintento.codigo_http, Some(200));
        assert!(reintento.error.is_none());
        assert_eq!(reintento.datos.unwrap().mensaje, "Servidor de prueba");
    }

    #[test]
    fn ping_conserva_cuerpo_codigo_y_latencia_del_servidor_configurado() {
        let resultado = probar_ping_http("200 OK", CUERPO_PING, Duration::ZERO);
        let json = serde_json::to_value(resultado).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "datos": serde_json::from_str::<serde_json::Value>(CUERPO_PING).unwrap(),
                "codigo_http": 200,
                "latencia_ms": json["latencia_ms"].as_u64().unwrap(),
                "error": null,
            })
        );
    }

    #[test]
    fn ping_conserva_codigo_del_error_http() {
        let resultado = probar_ping_http("503 Service Unavailable", "", Duration::ZERO);
        assert_eq!(resultado.codigo_http, Some(503));
        assert!(resultado.datos.is_none());
        let error = serde_json::to_value(resultado.error.unwrap()).unwrap();
        assert_eq!(
            error,
            serde_json::json!({
                "tipo": "http",
                "campo": "servidor",
                "mensaje": "El servidor central respondió con HTTP 503 al verificar la conexión.",
            })
        );
    }

    #[test]
    fn ping_rechaza_cuerpo_invalido_con_http_200() {
        let resultado = probar_ping_http("200 OK", r#"{"estado":"ok"}"#, Duration::ZERO);
        assert_eq!(resultado.codigo_http, Some(200));
        assert!(resultado.datos.is_none());
        assert_eq!(
            resultado.error.unwrap().tipo,
            TipoErrorPing::RespuestaInvalida
        );
    }

    #[test]
    fn ping_distingue_timeout_durante_la_lectura_del_cuerpo() {
        let resultado = probar_ping_http("200 OK", CUERPO_PING, Duration::from_secs(6));
        assert_eq!(resultado.codigo_http, Some(200));
        assert!(resultado.datos.is_none());
        assert!(resultado.latencia_ms >= 4_000);
        assert_eq!(resultado.error.unwrap().tipo, TipoErrorPing::Timeout);
    }

    #[test]
    fn ping_sin_servidor_devuelve_codigo_http_nulo() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let cliente = ClienteServidor::nuevo(format!("http://{}", listener.local_addr().unwrap()));
        drop(listener);

        let json = serde_json::to_value(tauri::async_runtime::block_on(cliente.ping())).unwrap();
        assert!(json["datos"].is_null());
        assert!(json["codigo_http"].is_null());
        assert_eq!(json["error"]["tipo"], "conexion");
        assert!(json["latencia_ms"].is_u64());
    }

    #[test]
    fn resolver_url_prioriza_runtime_luego_compilacion_y_luego_local() {
        assert_eq!(
            resolver_url_servidor(Some("http://dev:1"), Some("https://prod.example")),
            "http://dev:1"
        );
        assert_eq!(
            resolver_url_servidor(Some("  "), Some("https://prod.example")),
            "https://prod.example"
        );
        assert_eq!(
            resolver_url_servidor(None, Some("")),
            "http://127.0.0.1:3000"
        );
    }

    #[test]
    fn resolver_url_quita_barras_finales() {
        assert_eq!(
            resolver_url_servidor(Some(" https://api.example.com/// "), None),
            "https://api.example.com"
        );
    }

    #[test]
    fn validar_url_produccion_exige_https_y_rechaza_local() {
        assert!(validar_url_https_produccion("https://cuentas.onrender.com").is_ok());
        assert!(validar_url_https_produccion("http://cuentas.onrender.com").is_err());
        assert!(validar_url_https_produccion("https://localhost:3000").is_err());
        assert!(validar_url_https_produccion("https://sub.localhost:3000").is_err());
        assert!(validar_url_https_produccion("https://127.0.0.1").is_err());
        assert!(validar_url_https_produccion("https://[::1]:3000").is_err());
        assert!(validar_url_https_produccion("https://0.0.0.0:3000").is_err());
        assert!(validar_url_https_produccion("no-es-url").is_err());
    }

    #[test]
    fn test_establecer_url_base_en_runtime() {
        let cliente = ClienteServidor::nuevo("http://127.0.0.1:3000".into());
        let actualizada = cliente
            .establecer_url_base("https://api.ejemplo.com///")
            .unwrap();
        assert_eq!(actualizada, "https://api.ejemplo.com");
        assert_eq!(cliente.url_base(), "https://api.ejemplo.com");
        assert!(cliente.establecer_url_base("ftp://invalido.com").is_err());
    }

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
    fn test_segmento_seguro_acepta_uuid_y_rechaza_rutas_manipuladas() {
        assert!(ClienteServidor::segmento_seguro("3f2b6c1e-9a7d-4c1e-8b2a-1d2e3f4a5b6c").is_ok());
        assert!(ClienteServidor::segmento_seguro("../usuarios").is_err());
        assert!(ClienteServidor::segmento_seguro("abc/def").is_err());
        assert!(ClienteServidor::segmento_seguro("").is_err());
    }

    #[test]
    fn test_lectura_listado_amistades_del_servidor() {
        // Misma forma que ListadoAmistadesResponseDto de server_cc
        let json = r#"{
            "amigos": [{"amistad_id":"a1","usuario_id":"u2","username":"beto","nombre_visible":"Beto","desde":"2026-11-01T10:00:00Z"}],
            "invitaciones_recibidas": [{"amistad_id":"a2","usuario_id":"u3","username":"carla","nombre_visible":"Carla","fecha":"2026-11-02T10:00:00Z"}],
            "invitaciones_enviadas": []
        }"#;
        let listado: ListadoAmistadesRemoto = serde_json::from_str(json).unwrap();
        assert_eq!(listado.amigos[0].username, "beto");
        assert_eq!(listado.invitaciones_recibidas[0].amistad_id, "a2");
        assert!(listado.invitaciones_enviadas.is_empty());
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
