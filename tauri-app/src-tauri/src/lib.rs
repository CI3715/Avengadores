use std::fs;
use std::sync::Mutex;
use tauri::{Manager, State};

pub mod adaptadores;
pub mod cola_offline;
pub mod servicios_remotos;
pub mod sesion;
pub mod sincronizacion;
pub mod vista_grupos;

use aplicacion::casos_de_uso::{
    ConsultarPatrimonioUseCase, CorregirMovimientoUseCase, CrearCategoriaUseCase, CrearCuentaCmd,
    CrearCuentaUseCase, EliminarTasaUseCase, ExportarLibroUseCase, GestionarMonedaBaseUseCase,
    GestionarMonedasUseCase, ImportarLibroUseCase, ListarCategoriasUseCase, ListarCuentasUseCase,
    ListarTasasUseCase, ObtenerDetalleCuentaUseCase, RegistrarMovimientoUseCase,
    RegistrarTasaUseCase,
};
use aplicacion::dtos::{
    CambiarMonedaBaseDto, CategoriaDto, ConfigurarExportacionDto, CorregirMovimientoDto,
    CrearCategoriaDto, CrearMonedaDto, CuentaDto, DetalleCuentaDto, EliminarTasaDto,
    ErrorValidacionDto, ImportarLibroDto, MonedaDto, MovimientoDetalleDto, PatrimonioDto,
    RegistrarMovimientoDto, RegistrarTasaDto, ResumenCuentasDto, TasaDto, TasaHistorialDto,
};
use aplicacion::ErrorAplicacion;
use infraestructura::{CifradorXChaCha20, GeneradorIdUuid, RelojSistema, RepositorioSqlite};
use servicios_remotos::cliente::ResultadoPingDto;
use servicios_remotos::{
    AmistadRemota, ClienteServidor, CrearGrupoRemoto, GastoRemoto, GrupoDetalleRemoto, GrupoRemoto,
    ListadoAmistadesRemoto, ListadoGruposRemoto, LoginPayload, MiembroGrupoRemoto,
    ParticipanteGastoRemoto, RegistrarGastoRemoto, RegistroPayload, ReglaDivision,
    UsuarioPublicoRemoto, UsuarioRemoto,
};
use sesion::{borrar_token_seguro, guardar_token_seguro, recuperar_token_seguro};
use vista_grupos::{GrupoDetalleDto, VistaPreviaDivisionDto, VistaPreviaPayload};

pub type CacheIndiceSugerencias =
    Option<((i64, usize), std::sync::Arc<aplicacion::IndiceSugerencias>)>;

/// Contenedor de estado global para la ejecucion de la aplicacion de escritorio Tauri.
/// Gestiona la instancia del repositorio SQLite enlazada al sistema de archivos local,
/// la conexión local auxiliar para cola offline/caché/sync, el cliente HTTP remoto y adaptadores.
pub struct AppState {
    pub repo: Mutex<RepositorioSqlite>,
    pub local_db: Mutex<rusqlite::Connection>,
    pub reloj: RelojSistema,
    pub generador_id: GeneradorIdUuid,
    pub dispositivo: String,
    pub cliente_servidor: ClienteServidor,
    pub indice_sugerencias: Mutex<CacheIndiceSugerencias>,
}

impl AppState {
    /// Invalida explícitamente el índice ligero en memoria de sugerencias (RF-INF-06).
    pub fn invalidar_indice_sugerencias(&self) {
        if let Ok(mut guard) = self.indice_sugerencias.lock() {
            *guard = None;
        }
    }

    /// Obtiene el índice ligero en memoria o lo reconstruye bajo demanda con un único MutexGuard (MI-30).
    pub fn obtener_o_construir_indice_sugerencias(
        &self,
    ) -> Result<std::sync::Arc<aplicacion::IndiceSugerencias>, ErrorValidacionDto> {
        let mut guard = self.indice_sugerencias.lock().map_err(error_sistema)?;

        let firma_actual = {
            let repo = self.repo.lock().map_err(error_sistema)?;
            repo.huella_eventos().map_err(a_dto)?
        };

        if let Some((firma_guardada, ref indice)) = *guard {
            if firma_guardada == firma_actual {
                return Ok(std::sync::Arc::clone(indice));
            }
        }

        let eventos = {
            use aplicacion::puertos::RepositorioLibro;
            let repo = self.repo.lock().map_err(error_sistema)?;
            repo.listar_eventos().map_err(a_dto)?
        };

        let nuevo_indice = std::sync::Arc::new(aplicacion::IndiceSugerencias::construir(&eventos));
        *guard = Some((firma_actual, std::sync::Arc::clone(&nuevo_indice)));
        Ok(nuevo_indice)
    }
}

/// Estructura de transferencia de datos enviada desde el cliente frontend para registrar una cuenta.
#[derive(Debug, serde::Deserialize)]
pub struct CrearCuentaPayload {
    pub nombre: String,
    pub tipo: String,
    pub moneda: String,
    pub saldo_inicial: rust_decimal::Decimal,
}

/// DTO retornado al registrar un usuario en el servidor central (RF-SOC-01).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UsuarioDto {
    pub id: String,
    pub nombre_de_usuario: String,
    pub nombre_visible: String,
    pub correo: String,
    pub creado_en: String,
}

impl From<UsuarioRemoto> for UsuarioDto {
    fn from(u: UsuarioRemoto) -> Self {
        Self {
            id: u.id,
            nombre_de_usuario: u.nombre_de_usuario,
            nombre_visible: u.nombre_visible,
            correo: u.correo,
            creado_en: u.creado_en,
        }
    }
}

/// DTO de la sesión activa con los datos de perfil del usuario (RF-SOC-02).
/// El token NO viaja a la interfaz: se queda en el llavero del sistema y solo lo usa Rust para llamar al servidor.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SesionActivaDto {
    pub nombre_visible: String,
    pub nombre_de_usuario: String,
    pub correo: String,
    /// Fecha de alta del usuario en el servidor (para "Mi perfil").
    pub creado_en: String,
    /// Vencimiento del token; vacío cuando la sesión se recupera al abrir la app (GET /usuarios/yo no lo informa).
    pub expira_en: String,
}

// ---------------------------------------------------------------------------
// Errores hacia la interfaz (RNF-18)
// Todos los comandos devuelven { campo, mensaje } para que el front pueda marcar
// el campo que falló. Los detalles técnicos se quedan en la consola de desarrollo.
// ---------------------------------------------------------------------------

/// Convierte un error de la capa de aplicación (casos de uso y repositorio) al formato de la interfaz.
fn a_dto(error: ErrorAplicacion) -> ErrorValidacionDto {
    error.a_dto()
}

/// Error de validación de un campo concreto, para las reglas que todavía viven en este archivo.
fn error_campo(campo: &str, mensaje: impl Into<String>) -> ErrorValidacionDto {
    ErrorValidacionDto {
        campo: campo.into(),
        mensaje: mensaje.into(),
    }
}

/// Error del sistema (por ejemplo, no se pudo bloquear el repositorio): mensaje genérico, sin trazas.
fn error_sistema(detalle: impl std::fmt::Display) -> ErrorValidacionDto {
    eprintln!("Error del sistema: {}", detalle);
    error_campo(
        "sistema",
        "No se pudo completar la operación local. Intente nuevamente.",
    )
}

/// Comando IPC para consultar el catálogo de monedas (base de fábrica + personalizadas) (RF-CAM-01).
#[tauri::command]
fn listar_monedas(state: State<'_, AppState>) -> Result<Vec<MonedaDto>, ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;

    let use_case = GestionarMonedasUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );

    use_case.listar().map_err(a_dto)
}

/// Comando IPC para registrar una nueva moneda personalizada en el libro (RF-CAM-01, INV-13).
#[tauri::command]
fn crear_moneda(
    state: State<'_, AppState>,
    payload: CrearMonedaDto,
) -> Result<MonedaDto, ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;

    let mut use_case = GestionarMonedasUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );

    use_case.crear(payload).map_err(a_dto)
}

/// Comando IPC para consultar las cuentas existentes y los subtotales por moneda (RF-LIB-01, INV-02).
#[tauri::command]
fn listar_cuentas(state: State<'_, AppState>) -> Result<ResumenCuentasDto, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;

    let use_case = ListarCuentasUseCase::nuevo(&*repo);
    use_case.ejecutar().map_err(a_dto)
}

/// Comando IPC para crear una nueva cuenta financiera en el libro inmutable (RF-SOC-03).
#[tauri::command]
fn crear_cuenta(
    state: State<'_, AppState>,
    payload: CrearCuentaPayload,
) -> Result<CuentaDto, ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;

    let mut use_case = CrearCuentaUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );

    let cmd = CrearCuentaCmd {
        nombre: payload.nombre,
        tipo: payload.tipo,
        moneda: payload.moneda,
        saldo_inicial: payload.saldo_inicial,
    };

    use_case.ejecutar(cmd).map_err(a_dto)
}

/// Comando IPC para consultar el catálogo de categorías (base + personalizadas) (RF-LIB-07).
#[tauri::command]
fn listar_categorias(
    state: State<'_, AppState>,
    incluir_archivadas: Option<bool>,
) -> Result<Vec<CategoriaDto>, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;

    let use_case = ListarCategoriasUseCase::nuevo(&*repo);
    use_case
        .ejecutar_con_archivadas(incluir_archivadas.unwrap_or(false))
        .map_err(a_dto)
}

/// Comando IPC para crear una categoría personalizada (RF-LIB-07).
#[tauri::command]
fn crear_categoria(
    state: State<'_, AppState>,
    payload: CrearCategoriaDto,
) -> Result<CategoriaDto, ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;

    let mut use_case = CrearCategoriaUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );

    let res = use_case.ejecutar_dto(payload).map_err(a_dto)?;
    drop(repo);
    state.invalidar_indice_sugerencias();
    Ok(res)
}

/// Comando IPC para registrar un gasto o ingreso (RF-LIB-03, RF-LIB-04).
#[tauri::command]
fn registrar_movimiento(
    state: State<'_, AppState>,
    payload: RegistrarMovimientoDto,
) -> Result<MovimientoDetalleDto, ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;

    let mut use_case = RegistrarMovimientoUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );

    let res = use_case.ejecutar(payload.into()).map_err(a_dto)?;
    drop(repo);
    state.invalidar_indice_sugerencias();
    Ok(res)
}

/// Comando IPC para corregir un movimiento previo mediante ajuste delta (RF-LIB-06).
#[tauri::command]
fn corregir_movimiento(
    state: State<'_, AppState>,
    payload: CorregirMovimientoDto,
) -> Result<MovimientoDetalleDto, ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;

    let mut use_case = CorregirMovimientoUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );

    let res = use_case.ejecutar(payload.into()).map_err(a_dto)?;
    drop(repo);
    state.invalidar_indice_sugerencias();
    Ok(res)
}

/// Comando IPC para obtener el saldo actual y el desglose de movimientos de una cuenta (RF-LIB-09).
#[tauri::command]
fn obtener_detalle_cuenta(
    state: State<'_, AppState>,
    cuenta_id: String,
) -> Result<DetalleCuentaDto, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;

    let use_case = ObtenerDetalleCuentaUseCase::nuevo(&*repo);
    use_case.ejecutar(&cuenta_id).map_err(a_dto)
}

/// Comando IPC para registrar una nueva tasa de cambio (INV-13, RF-CAM-03).
/// Delega en RegistrarTasaUseCase, que valida monedas del catálogo y distintas, valor mayor que cero,
/// fecha no futura y fuente obligatoria antes de guardar el evento TasaRegistrada.
#[tauri::command]
fn registrar_tasa(
    state: State<'_, AppState>,
    payload: RegistrarTasaDto,
) -> Result<TasaDto, ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;

    let mut use_case = RegistrarTasaUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );

    use_case.ejecutar(payload).map_err(a_dto)
}

/// Comando IPC para anular/eliminar una tasa de cambio mediante evento inmutable (INV-13, RF-CAM-06).
#[tauri::command]
fn eliminar_tasa(
    state: State<'_, AppState>,
    payload: EliminarTasaDto,
) -> Result<(), ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;

    let mut use_case = EliminarTasaUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );

    use_case.ejecutar(payload).map_err(a_dto)
}

/// Comando IPC para listar el historial de tasas de cambio (RF-CAM-03, RF-CAM-06).
/// Delega en ListarTasasUseCase: devuelve todas las tasas (las eliminadas con `eliminada: true`)
/// ordenadas de la vigente a la más antigua: fecha más reciente primero y, si comparten fecha,
/// la registrada más recientemente. Con `par` (ej. "USD/VES") filtra ese par en cualquier sentido.
#[tauri::command]
fn listar_historial_tasas(
    state: State<'_, AppState>,
    par: Option<String>,
) -> Result<Vec<TasaHistorialDto>, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;

    let use_case = ListarTasasUseCase::nuevo(&*repo);
    use_case.ejecutar(par.as_deref()).map_err(a_dto)
}

/// Comando IPC para cambiar la moneda base del libro (RF-CAM-02, INV-13).
#[tauri::command]
fn cambiar_moneda_base(
    state: State<'_, AppState>,
    payload: CambiarMonedaBaseDto,
) -> Result<(), ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;

    let mut use_case = GestionarMonedaBaseUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );

    use_case.cambiar(payload).map_err(a_dto)
}

/// Comando IPC para consultar la moneda base activa del libro (RF-CAM-02).
#[tauri::command]
fn obtener_moneda_base(state: State<'_, AppState>) -> Result<String, ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;

    let use_case = GestionarMonedaBaseUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );

    use_case.obtener().map_err(a_dto)
}

/// Comando IPC para consultar el patrimonio consolidado del usuario (RF-CAM-04, ESC-01).
#[tauri::command]
fn consultar_patrimonio(
    state: State<'_, AppState>,
    fecha: Option<chrono::NaiveDate>,
) -> Result<PatrimonioDto, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;

    let use_case = ConsultarPatrimonioUseCase::nuevo(&*repo).con_reloj(&state.reloj);
    use_case.ejecutar(fecha).map_err(a_dto)
}

// ---------------------------------------------------------------------------
// Comandos IPC de Autenticación y Gestión de Sesión (Entrega 5: RF-SOC-01, RF-SOC-02, RES-07)
// Conectan Tauri con server_cc, protegen credenciales en Keyring y garantizan autonomía offline (RNF-17).
// ---------------------------------------------------------------------------

/// Verifica la conexión con el servidor configurado (Entrega 1).
#[tauri::command]
async fn ping_servidor(app: tauri::AppHandle) -> ResultadoPingDto {
    let state = app.state::<AppState>();
    state.cliente_servidor.ping().await
}

/// Comando IPC para registrar un nuevo usuario en el servidor central (RF-SOC-01).
#[tauri::command]
async fn registrar_usuario(
    state: State<'_, AppState>,
    payload: RegistroPayload,
) -> Result<UsuarioDto, ErrorValidacionDto> {
    let usuario_remoto = state.cliente_servidor.registrar(&payload).await?;
    Ok(usuario_remoto.into())
}

/// Comando IPC para iniciar sesión con credenciales en el servidor central (RF-SOC-02, RES-07).
/// Al ser exitoso, almacena de forma segura el token JWT en el llavero del SO y retorna la sesión activa.
#[tauri::command]
async fn iniciar_sesion(
    state: State<'_, AppState>,
    payload: LoginPayload,
) -> Result<SesionActivaDto, ErrorValidacionDto> {
    let respuesta = state.cliente_servidor.login(&payload).await?;
    guardar_token_seguro(&respuesta.token).map_err(|e| {
        error_campo(
            "sesion",
            format!("No se pudo guardar la sesión de forma segura: {}", e),
        )
    })?;

    if let Ok(conn) = state.local_db.lock() {
        let _ = sincronizacion::guardar_usuario_activo(&conn, &respuesta.usuario.id);
    }

    Ok(SesionActivaDto {
        nombre_visible: respuesta.usuario.nombre_visible,
        nombre_de_usuario: respuesta.usuario.nombre_de_usuario,
        correo: respuesta.usuario.correo,
        creado_en: respuesta.usuario.creado_en,
        expira_en: respuesta.expira_en,
    })
}

/// Comando IPC para restaurar la sesión activa al arrancar la aplicación o verificar su vigencia.
/// Busca el token en el llavero del SO y consulta GET /usuarios/yo (RF-SOC-02, RNF-17).
/// Si el token expiró (401), lo purga del llavero y notifica al usuario sin afectar la operativa local.
#[tauri::command]
async fn obtener_sesion_activa(
    state: State<'_, AppState>,
) -> Result<Option<SesionActivaDto>, ErrorValidacionDto> {
    let token = match recuperar_token_seguro() {
        Some(t) => t,
        None => return Ok(None),
    };

    match state.cliente_servidor.obtener_perfil(&token).await {
        Ok(usuario) => {
            if let Ok(conn) = state.local_db.lock() {
                let _ = sincronizacion::guardar_usuario_activo(&conn, &usuario.id);
            }

            Ok(Some(SesionActivaDto {
                nombre_visible: usuario.nombre_visible,
                nombre_de_usuario: usuario.nombre_de_usuario,
                correo: usuario.correo,
                creado_en: usuario.creado_en,
                expira_en: "".to_string(),
            }))
        }
        Err(e) => {
            if e.campo == "sesion" {
                let _ = borrar_token_seguro();
                if let Ok(conn) = state.local_db.lock() {
                    let _ = sincronizacion::limpiar_usuario_activo(&conn);
                }
            }
            Err(e)
        }
    }
}

/// Comando IPC para cerrar la sesión activa (RF-SOC-02).
/// Elimina el token de acceso del almacén de secretos del sistema operativo.
#[tauri::command]
async fn cerrar_sesion(state: State<'_, AppState>) -> Result<(), ErrorValidacionDto> {
    borrar_token_seguro().map_err(error_sistema)?;
    if let Ok(conn) = state.local_db.lock() {
        let _ = sincronizacion::limpiar_usuario_activo(&conn);
    }
    Ok(())
}

/// Comando IPC para consultar la URL del servidor central vigente en runtime (ME-04).
#[tauri::command]
fn obtener_url_servidor(state: State<'_, AppState>) -> Result<String, ErrorValidacionDto> {
    Ok(state.cliente_servidor.url_base())
}

/// Comando IPC para actualizar y persistir la URL del servidor central en runtime (ME-04, MI-28).
#[tauri::command]
fn configurar_url_servidor(
    state: State<'_, AppState>,
    url: String,
) -> Result<String, ErrorValidacionDto> {
    let validada = state.cliente_servidor.establecer_url_base(&url)?;
    let conn = state.local_db.lock().map_err(error_sistema)?;
    sincronizacion::guardar_url_servidor_local(&conn, &validada).map_err(error_sistema)?;
    Ok(validada)
}

// ---------------------------------------------------------------------------
// Comandos IPC de Directorio y Amistades (Entrega 6: RF-SOC-04, RF-SOC-05, RF-SOC-06, INV-10)
// Requieren sesión: el token se toma del llavero aquí en Rust; la interfaz nunca lo ve.
// Si el servidor dice que el token venció (401), se borra del llavero y se responde { campo: "sesion" }.
// Ningún dato del libro personal viaja en estas peticiones (INV-16).
// ---------------------------------------------------------------------------

/// Datos para invitar a un usuario (el id viene de la búsqueda exacta).
#[derive(Debug, serde::Deserialize)]
pub struct InvitarAmigoPayload {
    pub usuario_id: String,
}

/// Respuesta del destinatario a una invitación de amistad.
#[derive(Debug, serde::Deserialize)]
pub struct ResponderInvitacionAmistadPayload {
    pub amistad_id: String,
    pub aceptar: bool,
}

/// Amistad que se quiere eliminar.
#[derive(Debug, serde::Deserialize)]
pub struct EliminarAmistadPayload {
    pub amistad_id: String,
}

/// Token de la sesión guardado en el llavero; sin él, las funciones compartidas piden iniciar sesión.
fn token_de_sesion() -> Result<String, ErrorValidacionDto> {
    recuperar_token_seguro()
        .ok_or_else(|| error_campo("sesion", "Inicia sesión para usar amigos y grupos."))
}

/// Si el servidor respondió que la sesión venció, borra el token y limpia el usuario activo local (MI-28).
fn purgar_si_vencida<T>(
    state: &AppState,
    resultado: Result<T, ErrorValidacionDto>,
) -> Result<T, ErrorValidacionDto> {
    if let Err(error) = &resultado {
        if error.campo == "sesion" {
            let _ = borrar_token_seguro();
            if let Ok(conn) = state.local_db.lock() {
                let _ = sincronizacion::limpiar_usuario_activo(&conn);
            }
        }
    }
    resultado
}

/// Comando IPC para buscar un usuario por nombre de usuario exacto (RF-SOC-04). No devuelve el correo.
#[tauri::command]
async fn buscar_usuario(
    state: State<'_, AppState>,
    usuario: String,
) -> Result<UsuarioPublicoRemoto, ErrorValidacionDto> {
    let usuario_limpio = usuario.trim();
    if usuario_limpio.is_empty() {
        return Err(error_campo(
            "usuario",
            "Escribe el nombre de usuario a buscar.",
        ));
    }
    let token = token_de_sesion()?;
    purgar_si_vencida(
        &state,
        state
            .cliente_servidor
            .buscar_usuario(&token, usuario_limpio)
            .await,
    )
}

/// Comando IPC para listar amigos e invitaciones pendientes enviadas y recibidas (RF-SOC-05).
#[tauri::command]
async fn listar_amistades(
    state: State<'_, AppState>,
) -> Result<ListadoAmistadesRemoto, ErrorValidacionDto> {
    let token = token_de_sesion()?;
    purgar_si_vencida(
        &state,
        state.cliente_servidor.listar_amistades(&token).await,
    )
}

/// Comando IPC para enviar una invitación de amistad (RF-SOC-05, INV-10).
#[tauri::command]
async fn invitar_amigo(
    state: State<'_, AppState>,
    payload: InvitarAmigoPayload,
) -> Result<AmistadRemota, ErrorValidacionDto> {
    let token = token_de_sesion()?;
    purgar_si_vencida(
        &state,
        state
            .cliente_servidor
            .invitar_amigo(&token, &payload.usuario_id)
            .await,
    )
}

/// Comando IPC para aceptar o rechazar una invitación recibida (solo el destinatario, RF-SOC-05).
#[tauri::command]
async fn responder_invitacion_amistad(
    state: State<'_, AppState>,
    payload: ResponderInvitacionAmistadPayload,
) -> Result<AmistadRemota, ErrorValidacionDto> {
    let token = token_de_sesion()?;
    purgar_si_vencida(
        &state,
        state
            .cliente_servidor
            .responder_invitacion_amistad(&token, &payload.amistad_id, payload.aceptar)
            .await,
    )
}

/// Comando IPC para eliminar una amistad; los grupos y gastos ya compartidos no cambian (RF-SOC-06).
#[tauri::command]
async fn eliminar_amistad(
    state: State<'_, AppState>,
    payload: EliminarAmistadPayload,
) -> Result<(), ErrorValidacionDto> {
    let token = token_de_sesion()?;
    purgar_si_vencida(
        &state,
        state
            .cliente_servidor
            .eliminar_amistad(&token, &payload.amistad_id)
            .await,
    )
}

// ---------------------------------------------------------------------------
// Comandos IPC de Grupos y Gastos Compartidos (Entrega 6: RF-COM-01, 02, 04, 05, 08, INV-17, ESC-08)
// Igual que amistades: requieren sesión y el token se queda en Rust. El servidor revisa en cada operación
// que quien pide sea miembro (RNF-07); un no miembro recibe lo mismo que si el grupo no existiera.
// ---------------------------------------------------------------------------

/// Grupo elegido (para ver su detalle).
#[derive(Debug, serde::Deserialize)]
pub struct GrupoPayload {
    pub grupo_id: String,
}

/// El administrador invita a un amigo al grupo.
#[derive(Debug, serde::Deserialize)]
pub struct InvitarMiembroGrupoPayload {
    pub grupo_id: String,
    pub usuario_id: String,
}

/// El invitado acepta o rechaza entrar al grupo.
#[derive(Debug, serde::Deserialize)]
pub struct ResponderInvitacionGrupoPayload {
    pub grupo_id: String,
    pub aceptar: bool,
}

/// Participante del gasto tal como lo envía el formulario: el porcentaje o monto fijo con punto decimal.
#[derive(Debug, serde::Deserialize)]
pub struct ParticipanteGastoPayload {
    pub usuario_id: String,
    pub valor: Option<String>,
}

/// Datos del formulario "Nuevo gasto".
#[derive(Debug, serde::Deserialize)]
pub struct RegistrarGastoPayload {
    pub grupo_id: String,
    pub concepto: String,
    pub monto: String, // con punto decimal, ej. "100.00"
    pub fecha: String, // "AAAA-MM-DD"
    pub pagado_por: String,
    pub regla: ReglaDivision,
    pub participantes: Vec<ParticipanteGastoPayload>,
}

/// Datos del formulario "Nuevo gasto" cuando se guarda en cola offline (Punto 11).
#[derive(Debug, serde::Deserialize)]
pub struct GastoGrupoOfflinePayload {
    pub concepto: String,
    pub monto: String,
    pub fecha: String,
    pub pagado_por: String,
    pub regla: ReglaDivision,
    pub participantes: Vec<ParticipanteGastoPayload>,
    pub nombre_grupo: String,
    pub moneda: String,
}

/// Convierte un texto con punto decimal en un decimal exacto; si no se puede, error en el campo indicado.
fn decimal_de_texto(
    texto: &str,
    campo: &str,
    mensaje: &str,
) -> Result<rust_decimal::Decimal, ErrorValidacionDto> {
    texto
        .trim()
        .parse::<rust_decimal::Decimal>()
        .map_err(|_| error_campo(campo, mensaje))
}

/// Comando IPC para listar mis grupos y mis invitaciones pendientes a grupos.
#[tauri::command]
async fn listar_grupos(
    state: State<'_, AppState>,
) -> Result<ListadoGruposRemoto, ErrorValidacionDto> {
    let token = token_de_sesion()?;
    match state.cliente_servidor.listar_grupos(&token).await {
        Ok(listado) => {
            if let Ok(conn) = state.local_db.lock() {
                let ahora = chrono::Utc::now().to_rfc3339();
                let json_str = serde_json::to_string(&listado).unwrap_or_default();
                let _ = sincronizacion::guardar_copia_listado_grupos(&conn, &json_str, &ahora);
            }
            Ok(listado)
        }
        Err(e) if e.campo == "servidor" => {
            // Sin conexión: responder desde copia local (Punto 13)
            let conn = state.local_db.lock().map_err(error_sistema)?;
            if let Ok(Some((json_str, actualizado_en))) =
                sincronizacion::obtener_copia_listado_grupos(&conn)
            {
                if let Ok(mut copia) = serde_json::from_str::<ListadoGruposRemoto>(&json_str) {
                    copia.es_copia_local = true;
                    copia.actualizado_en = Some(actualizado_en);
                    return Ok(copia);
                }
            }
            Err(e)
        }
        Err(e) => purgar_si_vencida(&state, Err(e)),
    }
}

/// Comando IPC para crear un grupo; quien lo crea queda como administrador (RF-COM-01).
#[tauri::command]
async fn crear_grupo(
    state: State<'_, AppState>,
    payload: CrearGrupoRemoto,
) -> Result<GrupoRemoto, ErrorValidacionDto> {
    let token = token_de_sesion()?;
    purgar_si_vencida(
        &state,
        state.cliente_servidor.crear_grupo(&token, &payload).await,
    )
}

/// Comando IPC para que el administrador invite a un amigo al grupo (RF-COM-02).
#[tauri::command]
async fn invitar_miembro_grupo(
    state: State<'_, AppState>,
    payload: InvitarMiembroGrupoPayload,
) -> Result<MiembroGrupoRemoto, ErrorValidacionDto> {
    let token = token_de_sesion()?;
    purgar_si_vencida(
        &state,
        state
            .cliente_servidor
            .invitar_miembro_grupo(&token, &payload.grupo_id, &payload.usuario_id)
            .await,
    )
}

/// Comando IPC para aceptar o rechazar una invitación a un grupo (RF-COM-02).
#[tauri::command]
async fn responder_invitacion_grupo(
    state: State<'_, AppState>,
    payload: ResponderInvitacionGrupoPayload,
) -> Result<MiembroGrupoRemoto, ErrorValidacionDto> {
    let token = token_de_sesion()?;
    purgar_si_vencida(
        &state,
        state
            .cliente_servidor
            .responder_invitacion_grupo(&token, &payload.grupo_id, payload.aceptar)
            .await,
    )
}

/// Comando IPC para ver un grupo con sus miembros, gastos y balances, ya listos para mostrar (INV-17, RF-COM-08).
#[tauri::command]
async fn obtener_grupo(
    state: State<'_, AppState>,
    payload: GrupoPayload,
) -> Result<GrupoDetalleDto, ErrorValidacionDto> {
    let token = token_de_sesion()?;
    match state
        .cliente_servidor
        .obtener_grupo_detallado(&token, &payload.grupo_id)
        .await
    {
        Ok(detalle) => {
            if let Ok(conn) = state.local_db.lock() {
                let ahora = chrono::Utc::now().to_rfc3339();
                let json_str = serde_json::to_string(&detalle).unwrap_or_default();
                let _ = sincronizacion::guardar_copia_grupo(
                    &conn,
                    &payload.grupo_id,
                    &json_str,
                    &ahora,
                );
            }
            Ok(detalle.into())
        }
        Err(e) if e.status == Some(404) || e.dto.campo == "no_encontrado" => {
            // Ya no es miembro / grupo inexistente (HTTP 404): borrar copia local (MI-07)
            if let Ok(conn) = state.local_db.lock() {
                let _ = sincronizacion::eliminar_copia_grupo(&conn, &payload.grupo_id);
            }
            Err(e.dto)
        }
        Err(e) if e.es_error_red => {
            // Sin conexión real: responder desde copia local
            let conn = state.local_db.lock().map_err(error_sistema)?;
            if let Ok(Some((json_str, actualizado_en))) =
                sincronizacion::obtener_copia_grupo(&conn, &payload.grupo_id)
            {
                if let Ok(detalle_remoto) = serde_json::from_str::<GrupoDetalleRemoto>(&json_str) {
                    let mut dto: GrupoDetalleDto = detalle_remoto.into();
                    dto.es_copia_local = true;
                    dto.actualizado_en = Some(actualizado_en);
                    return Ok(dto);
                }
            }
            Err(e.dto)
        }
        Err(e) => purgar_si_vencida(&state, Err(e.dto)),
    }
}

/// Resultado estructurado al registrar un gasto de grupo desde Tauri (MI-07).
#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum ResultadoRegistroGastoDto {
    Registrado { gasto: GastoRemoto },
    EnCola { id: String },
}

fn guardar_gasto_en_cola_red(
    conn: &rusqlite::Connection,
    key: &str,
    grupo: &GrupoRemoto,
    gasto: &RegistrarGastoRemoto,
) -> Result<ResultadoRegistroGastoDto, ErrorValidacionDto> {
    let mut val = serde_json::to_value(gasto).map_err(error_sistema)?;
    val["nombre_grupo"] = serde_json::Value::String(grupo.nombre.clone());
    val["moneda"] = serde_json::Value::String(grupo.moneda.clone());
    val["decimales"] = serde_json::json!(grupo.decimales);
    let payload_json = serde_json::to_string(&val).map_err(error_sistema)?;
    let id_cola = uuid::Uuid::new_v4().to_string();
    sincronizacion::persistencia_local::encolar_gasto_offline(
        conn,
        &id_cola,
        key,
        &grupo.id,
        &payload_json,
    )
    .map_err(|err_sql| {
        error_campo(
            "cola_offline",
            format!(
                "Sin conexión y no se pudo guardar en la cola local: {}",
                err_sql
            ),
        )
    })?;
    Ok(ResultadoRegistroGastoDto::EnCola { id: id_cola })
}

/// Comando IPC para registrar un gasto compartido (RF-COM-04, RF-COM-05).
/// Valida simétricamente antes de enviar, solo encola ante fallo real de red (MI-07, MI-08).
#[tauri::command]
async fn registrar_gasto(
    state: State<'_, AppState>,
    payload: RegistrarGastoPayload,
) -> Result<ResultadoRegistroGastoDto, ErrorValidacionDto> {
    let concepto_trim = payload.concepto.trim();
    if concepto_trim.is_empty() {
        return Err(error_campo("concepto", "El concepto no puede estar vacío."));
    }
    let monto = decimal_de_texto(
        &payload.monto,
        "monto",
        "Escribe un monto válido, por ejemplo 100,00.",
    )?;
    if chrono::NaiveDate::parse_from_str(&payload.fecha, "%Y-%m-%d").is_err() {
        return Err(error_campo(
            "fecha",
            "La fecha debe tener el formato AAAA-MM-DD.",
        ));
    }

    let participantes = payload
        .participantes
        .iter()
        .map(|p| {
            let valor = match p.valor.as_deref() {
                Some(texto) if !texto.trim().is_empty() => Some(decimal_de_texto(
                    texto,
                    "participantes",
                    "Revisa el porcentaje o monto de cada participante.",
                )?),
                _ => None,
            };
            Ok(ParticipanteGastoRemoto {
                usuario_id: p.usuario_id.clone(),
                valor,
            })
        })
        .collect::<Result<Vec<_>, ErrorValidacionDto>>()?;

    if payload.pagado_por.trim().is_empty() {
        return Err(error_campo(
            "pagado_por",
            "Debes indicar quién pagó el gasto.",
        ));
    }

    let gasto = RegistrarGastoRemoto {
        concepto: concepto_trim.to_string(),
        monto,
        fecha: payload.fecha,
        pagado_por: payload.pagado_por,
        regla: payload.regla,
        participantes,
    };

    let token = token_de_sesion()?;
    let grupo = match grupo_local_para_gasto(&state, &payload.grupo_id) {
        Ok(grupo) => grupo,
        Err(error) if error.campo == "grupo_id" => {
            purgar_si_vencida(
                &state,
                state
                    .cliente_servidor
                    .obtener_grupo(&token, &payload.grupo_id)
                    .await,
            )?
            .grupo
        }
        Err(error) => return Err(error),
    };
    validar_gasto_grupo_local(&gasto, grupo.decimales)?;
    let key = cola_offline::despachador::generar_clave_idempotencia();

    let resultado = state
        .cliente_servidor
        .registrar_gasto_con_idempotencia_detallado(&token, &payload.grupo_id, &gasto, Some(&key))
        .await;

    match resultado {
        Ok(gasto_creado) => Ok(ResultadoRegistroGastoDto::Registrado {
            gasto: gasto_creado,
        }),
        Err(e) if e.es_error_red => {
            // Fallo de transporte/red únicamente (MI-07): encolar en SQLite local con Idempotency-Key.
            let conn = state.local_db.lock().map_err(error_sistema)?;
            guardar_gasto_en_cola_red(&conn, &key, &grupo, &gasto)
        }
        Err(e) => purgar_si_vencida(&state, Err(e.dto)),
    }
}

/// Comando IPC de la vista previa en vivo de "Nuevo gasto": cuánto le toca a cada uno, qué parte lleva residuo
/// y, si no cuadra, la diferencia exacta. Se calcula aquí en Rust (sin servidor) con decimales exactos (RNF-08).
#[tauri::command]
fn previsualizar_division(
    payload: VistaPreviaPayload,
    decimales: Option<u32>,
) -> VistaPreviaDivisionDto {
    vista_grupos::previsualizar_division_con_precision(&payload, decimales.unwrap_or(2))
}

/// Asocia localmente un grupo a una cuenta personal activa en su misma moneda (INV-18, RF-COM-10).
/// Valida la cuenta y su compatibilidad de moneda, y despacha las cuotas retenidas pendientes.
#[tauri::command]
async fn asociar_cuenta_grupo(
    state: State<'_, AppState>,
    grupo_id: String,
    cuenta_id: String,
) -> Result<usize, ErrorValidacionDto> {
    let grupo = match grupo_local_para_gasto(&state, &grupo_id) {
        Ok(grupo) => grupo,
        Err(error) if error.campo == "grupo_id" => {
            let token = token_de_sesion()?;
            purgar_si_vencida(
                &state,
                state
                    .cliente_servidor
                    .obtener_grupo(&token, &grupo_id)
                    .await,
            )?
            .grupo
        }
        Err(error) => return Err(error),
    };

    let (_cuenta_moneda, usuario_id_local) = {
        let repo = state.repo.lock().map_err(error_sistema)?;
        let use_case = ListarCuentasUseCase::nuevo(&*repo);
        let resumen = use_case.ejecutar().map_err(a_dto)?;
        let cuenta = resumen
            .cuentas
            .iter()
            .find(|c| c.id == cuenta_id)
            .ok_or_else(|| error_campo("cuenta_id", "La cuenta no existe o está inactiva."))?;

        let conn = state.local_db.lock().map_err(error_sistema)?;

        if !grupo
            .moneda
            .trim()
            .eq_ignore_ascii_case(cuenta.moneda.trim())
        {
            return Err(error_campo(
                "cuenta_id",
                format!(
                    "La moneda de la cuenta ({}) no coincide con la moneda del grupo ({}).",
                    cuenta.moneda, grupo.moneda,
                ),
            ));
        }

        sincronizacion::asociar_cuenta_a_grupo(&conn, &grupo_id, &cuenta_id)
            .map_err(error_sistema)?;

        let u_id = sincronizacion::obtener_usuario_activo(&conn);
        (cuenta.moneda.clone(), u_id)
    };

    let usuario_id = match usuario_id_local {
        Some(id) if !id.trim().is_empty() => id.trim().to_string(),
        _ => match recuperar_token_seguro() {
            Some(token) => match state.cliente_servidor.obtener_perfil(&token).await {
                Ok(u) => {
                    if let Ok(conn) = state.local_db.lock() {
                        let _ = sincronizacion::guardar_usuario_activo(&conn, &u.id);
                    }
                    u.id
                }
                Err(e) => return purgar_si_vencida(&state, Err(e)),
            },
            None => {
                return Err(error_campo(
                    "sesion",
                    "Inicia sesión para asociar la cuenta y aplicar tus cuotas pendientes.",
                ))
            }
        },
    };

    let aplicadas = {
        let mut repo = state.repo.lock().map_err(error_sistema)?;
        let local_conn = state.local_db.lock().map_err(error_sistema)?;
        sincronizacion::despachar_partes_pendientes_grupo(
            &mut repo,
            &local_conn,
            &state.reloj,
            &state.generador_id,
            &state.dispositivo,
            &usuario_id,
            &grupo_id,
            &cuenta_id,
        )
        .map_err(|e| error_campo("cuenta_id", &e))?
    };
    state.invalidar_indice_sugerencias();
    Ok(aplicadas)
}

/// Consulta la cuenta personal asociada a un grupo en este dispositivo (INV-18).
#[tauri::command]
fn obtener_cuenta_grupo(
    state: State<'_, AppState>,
    grupo_id: String,
) -> Result<Option<String>, ErrorValidacionDto> {
    let conn = state.local_db.lock().map_err(error_sistema)?;
    sincronizacion::obtener_cuenta_de_grupo(&conn, &grupo_id).map_err(error_sistema)
}

/// Lista las cuotas retenidas pendientes de aplicar por falta de cuenta asignada (RF-COM-10, Punto 8).
#[tauri::command]
fn listar_partes_pendientes(
    state: State<'_, AppState>,
) -> Result<Vec<sincronizacion::PartePendienteDto>, ErrorValidacionDto> {
    let conn = state.local_db.lock().map_err(error_sistema)?;
    sincronizacion::listar_partes_pendientes_dtos(&conn).map_err(error_sistema)
}

/// Ejecuta la sincronización completa: despacha la cola offline y aplica cambios remotos (ESC-05, Punto 6).
#[tauri::command]
async fn sincronizar_ahora(
    state: State<'_, AppState>,
) -> Result<sincronizacion::SincronizacionResultadoDto, ErrorValidacionDto> {
    let token = token_de_sesion()?;
    let usuario = match state.cliente_servidor.obtener_perfil(&token).await {
        Ok(u) => {
            if let Ok(conn) = state.local_db.lock() {
                let _ = sincronizacion::guardar_usuario_activo(&conn, &u.id);
            }
            u
        }
        Err(e) => return purgar_si_vencida(&state, Err(e)),
    };

    let res = sincronizacion::sincronizar_todo(
        &state.repo,
        &state.local_db,
        &state.cliente_servidor,
        &token,
        &state.reloj,
        &state.generador_id,
        &state.dispositivo,
        &usuario.id,
    )
    .await;

    if res.is_ok() {
        state.invalidar_indice_sugerencias();
    }

    purgar_si_vencida(&state, res)
}

/// Encola un gasto de grupo validado cuando no hay conexión disponible (RNF-17, ESC-09, Punto 11).
#[tauri::command]
fn registrar_gasto_grupo_offline(
    state: State<'_, AppState>,
    grupo_id: String,
    payload: GastoGrupoOfflinePayload,
) -> Result<String, ErrorValidacionDto> {
    let concepto_trim = payload.concepto.trim();
    if concepto_trim.is_empty() {
        return Err(error_campo("concepto", "El concepto no puede estar vacío."));
    }

    let monto = decimal_de_texto(
        &payload.monto,
        "monto",
        "Escribe un monto válido, por ejemplo 100,00.",
    )?;

    if chrono::NaiveDate::parse_from_str(&payload.fecha, "%Y-%m-%d").is_err() {
        return Err(error_campo(
            "fecha",
            "La fecha debe tener el formato AAAA-MM-DD.",
        ));
    }

    let participantes = payload
        .participantes
        .iter()
        .map(|p| {
            let valor = match p.valor.as_deref() {
                Some(texto) if !texto.trim().is_empty() => Some(decimal_de_texto(
                    texto,
                    "participantes",
                    "Revisa el porcentaje o monto de cada participante.",
                )?),
                _ => None,
            };
            Ok(ParticipanteGastoRemoto {
                usuario_id: p.usuario_id.clone(),
                valor,
            })
        })
        .collect::<Result<Vec<_>, ErrorValidacionDto>>()?;

    let grupo = grupo_local_para_gasto(&state, &grupo_id)?;
    let gasto_validado = RegistrarGastoRemoto {
        concepto: concepto_trim.to_string(),
        monto,
        fecha: payload.fecha.clone(),
        pagado_por: payload.pagado_por.clone(),
        regla: payload.regla,
        participantes: participantes.clone(),
    };
    validar_gasto_grupo_local(&gasto_validado, grupo.decimales)?;

    let gasto_para_envio = serde_json::json!({
        "concepto": concepto_trim,
        "monto": monto,
        "fecha": payload.fecha,
        "pagado_por": payload.pagado_por,
        "regla": payload.regla,
        "decimales": grupo.decimales,
        "participantes": participantes,
        "nombre_grupo": grupo.nombre,
        "moneda": grupo.moneda,
    });

    let key = cola_offline::despachador::generar_clave_idempotencia();
    let conn = state.local_db.lock().map_err(error_sistema)?;
    let payload_str = serde_json::to_string(&gasto_para_envio).map_err(error_sistema)?;

    sincronizacion::guardar_en_cola_offline(&conn, &key, &grupo_id, &payload_str)
        .map_err(error_sistema)?;

    Ok(key)
}

/// Consulta el estado de sincronización y métricas locales sin tocar el servidor (Punto 1).
#[tauri::command]
fn obtener_estado_sincronizacion(
    state: State<'_, AppState>,
) -> Result<sincronizacion::EstadoSincronizacionDto, ErrorValidacionDto> {
    use aplicacion::puertos::RepositorioSincronizacion;
    let repo = state.repo.lock().map_err(error_sistema)?;
    let conn = state.local_db.lock().map_err(error_sistema)?;
    let cursor = match sincronizacion::obtener_usuario_activo(&conn) {
        Some(uid) if !uid.trim().is_empty() => repo.obtener_cursor(uid.trim()).unwrap_or(0),
        _ => 0,
    };
    let movimientos_aplicados = repo
        .contar_eventos_por_tipo("GastoDeGrupoAplicado")
        .unwrap_or(0);
    sincronizacion::obtener_estado_sincronizacion(&conn, cursor, movimientos_aplicados)
        .map_err(error_sistema)
}

/// Reinicia a cero el cursor de sincronización para pruebas de idempotencia únicamente en desarrollo (MI-30).
#[tauri::command]
fn reiniciar_cursor_sincronizacion(state: State<'_, AppState>) -> Result<(), ErrorValidacionDto> {
    #[cfg(not(debug_assertions))]
    {
        let _ = state;
        Err(error_campo(
            "modo_desarrollo",
            "Reiniciar el cursor solo está habilitado en modo desarrollo.",
        ))
    }
    #[cfg(debug_assertions)]
    {
        use aplicacion::puertos::RepositorioSincronizacion;
        let mut repo = state.repo.lock().map_err(error_sistema)?;
        let conn = state.local_db.lock().map_err(error_sistema)?;
        let usuario_id = sincronizacion::obtener_usuario_activo(&conn)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                error_campo("sesion", "No hay usuario activo para reiniciar el cursor.")
            })?;
        let cursor_actual = repo.obtener_cursor(&usuario_id).map_err(a_dto)?;
        repo.guardar_lote_con_cursor(&usuario_id, cursor_actual, 0, &[])
            .map_err(a_dto)?;
        Ok(())
    }
}

/// Obtiene las cuentas activas cuya moneda coincide con la del grupo (Punto 3).
#[tauri::command]
fn cuentas_para_grupo(
    state: State<'_, AppState>,
    moneda: String,
) -> Result<Vec<CuentaDto>, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;
    let use_case = ListarCuentasUseCase::nuevo(&*repo);
    let resumen = use_case.ejecutar().map_err(a_dto)?;
    let moneda_norm = moneda.trim().to_uppercase();
    let cuentas = resumen
        .cuentas
        .into_iter()
        .filter(|c| c.moneda.trim().to_uppercase() == moneda_norm)
        .collect();
    Ok(cuentas)
}

/// Lista los gastos pendientes y rechazados en la cola offline (Punto 4).
#[tauri::command]
fn listar_cola_offline(
    state: State<'_, AppState>,
) -> Result<Vec<sincronizacion::GastoColaOfflineDto>, ErrorValidacionDto> {
    let conn = state.local_db.lock().map_err(error_sistema)?;
    sincronizacion::listar_cola_offline_dtos(&conn).map_err(error_sistema)
}

/// Descarta un gasto en estado FALLIDO de la cola offline (Punto 5).
#[tauri::command]
fn descartar_gasto_fallido(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), ErrorValidacionDto> {
    let conn = state.local_db.lock().map_err(error_sistema)?;
    sincronizacion::descartar_gasto_fallido(&conn, &id)
        .map_err(|(campo, mensaje)| error_campo(&campo, mensaje))
}

// ---------------------------------------------------------------------------
// Comandos IPC de Sincronización Multi-Dispositivo y Respaldo (Entrega 8: RF-INT-01..07)
// ---------------------------------------------------------------------------

#[derive(Debug, serde::Deserialize)]
pub struct ConfigurarSyncPayload {
    pub tipo_destino: String, // "CARPETA" | "GIT"
    pub ruta_destino: String,
    pub url_git: Option<String>,
    pub rama_git: Option<String>,
    pub frase_paso: Option<String>,
    pub credenciales_git: Option<String>,
    #[serde(default)]
    pub borrar_credenciales_git: bool,
}

fn actualizar_credenciales_git_sync_con<G, B>(
    creds_a_guardar: Option<&str>,
    borrar_credenciales_git: bool,
    guardar: G,
    borrar: B,
) -> Result<(), ErrorValidacionDto>
where
    G: FnOnce(&str) -> Result<(), String>,
    B: FnOnce() -> Result<(), String>,
{
    if let Some(c) = creds_a_guardar {
        guardar(c).map_err(|e| error_campo("credenciales_git", e))?;
    } else if borrar_credenciales_git {
        borrar().map_err(|e| error_campo("borrar_credenciales_git", e))?;
    }
    Ok(())
}

#[derive(Debug, serde::Serialize)]
pub struct ConfigSyncDto {
    pub tipo_destino: Option<String>,
    pub ruta_destino: Option<String>,
    pub url_git: Option<String>,
    pub rama_git: Option<String>,
    pub tiene_frase_paso: bool,
    pub tiene_credenciales_git: bool,
    pub ultima_sincronizacion: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct ExportarCopiaPayload {
    pub ruta_archivo: String,
    pub frase_paso: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct ImportarCopiaPayload {
    pub ruta_archivo: String,
    pub frase_paso: Option<String>,
}

#[derive(Debug, serde::Serialize)]
pub struct ResumenImportacionDto {
    pub nuevos: usize,
    pub repetidos: usize,
    pub rechazados: usize,
    pub motivo_rechazos: Vec<String>,
}

#[derive(Debug, serde::Serialize)]
pub struct InspeccionCopiaSeguridadDto {
    pub cifrada: bool,
}

#[derive(Debug, serde::Deserialize)]
pub struct InspeccionarCopiaPayload {
    #[serde(alias = "rutaArchivo")]
    pub ruta_archivo: String,
}

#[tauri::command]
fn configurar_sincronizacion_multidispositivo(
    state: State<'_, AppState>,
    payload: ConfigurarSyncPayload,
) -> Result<(), ErrorValidacionDto> {
    let tipo = payload.tipo_destino.trim().to_uppercase();
    if tipo != "CARPETA" && tipo != "GIT" {
        return Err(error_campo(
            "tipo_destino",
            "El destino debe ser CARPETA o GIT.",
        ));
    }

    if payload.ruta_destino.trim().is_empty() {
        return Err(error_campo(
            "ruta_destino",
            "La ruta de destino es obligatoria.",
        ));
    }

    let (url_limpia, rama_limpia) = if tipo == "GIT" {
        let url = payload.url_git.as_deref().unwrap_or("").trim();
        if url.is_empty() {
            return Err(error_campo(
                "url_git",
                "La URL del repositorio Git es obligatoria.",
            ));
        }
        if url.starts_with('-') || url.chars().any(|c| c.is_control() || c.is_whitespace()) {
            return Err(error_campo(
                "url_git",
                "La URL del repositorio Git contiene caracteres o prefijos no permitidos.",
            ));
        }
        let rama = payload.rama_git.as_deref().unwrap_or("").trim();
        let rama_final = if rama.is_empty() {
            "main".to_string()
        } else {
            if rama.starts_with('-')
                || rama.contains("..")
                || rama.chars().any(|c| {
                    c.is_whitespace() || c.is_control() || matches!(c, '~' | '^' | ':' | '\\')
                })
            {
                return Err(error_campo(
                    "rama_git",
                    "El nombre de la rama Git contiene caracteres o prefijos no permitidos.",
                ));
            }
            rama.to_string()
        };
        (Some(url.to_string()), Some(rama_final))
    } else {
        (None, None)
    };

    // Validar frase de paso: si se suministra nueva, debe tener >= 12 caracteres.
    // Si viene null o vacía, debe haber una frase previa disponible en el llavero.
    let frase_a_guardar = match payload.frase_paso {
        Some(ref f) if !f.trim().is_empty() => {
            if f.trim().len() < 12 {
                return Err(error_campo(
                    "frase_paso",
                    "La frase de paso debe tener al menos 12 caracteres.",
                ));
            }
            Some(f.trim().to_string())
        }
        _ => {
            if sesion::recuperar_frase_paso_sync().is_none() {
                return Err(error_campo(
                    "frase_paso",
                    "Debes ingresar una frase de paso de al menos 12 caracteres.",
                ));
            }
            None
        }
    };

    let creds_a_guardar = match payload.credenciales_git {
        Some(ref c) if !c.trim().is_empty() => Some(c.trim().to_string()),
        _ => None,
    };

    // Validar y guardar/borrar credenciales Git primero antes de sobrescribir frase_paso (MI-19, MI-28)
    actualizar_credenciales_git_sync_con(
        creds_a_guardar.as_deref(),
        payload.borrar_credenciales_git,
        sesion::guardar_credenciales_git_sync,
        sesion::borrar_credenciales_git_sync,
    )?;
    if let Some(ref f) = frase_a_guardar {
        sesion::guardar_frase_paso_sync(f).map_err(|e| error_campo("frase_paso", e))?;
    }

    let conn = state.local_db.lock().map_err(error_sistema)?;

    sincronizacion::guardar_sync_config(&conn, "tipo_destino", &tipo).map_err(error_sistema)?;
    sincronizacion::guardar_sync_config(&conn, "ruta_destino", payload.ruta_destino.trim())
        .map_err(error_sistema)?;
    if let Some(url) = url_limpia {
        sincronizacion::guardar_sync_config(&conn, "url_git", &url).map_err(error_sistema)?;
    } else {
        sincronizacion::guardar_sync_config(&conn, "url_git", "").map_err(error_sistema)?;
    }
    if let Some(rama) = rama_limpia {
        sincronizacion::guardar_sync_config(&conn, "rama_git", &rama).map_err(error_sistema)?;
    } else {
        sincronizacion::guardar_sync_config(&conn, "rama_git", "").map_err(error_sistema)?;
    }

    Ok(())
}

#[tauri::command]
fn obtener_configuracion_sincronizacion(
    state: State<'_, AppState>,
) -> Result<ConfigSyncDto, ErrorValidacionDto> {
    let conn = state.local_db.lock().map_err(error_sistema)?;

    let tipo_destino = sincronizacion::obtener_sync_config(&conn, "tipo_destino")
        .map_err(error_sistema)?
        .filter(|s| !s.trim().is_empty());
    let ruta_destino = sincronizacion::obtener_sync_config(&conn, "ruta_destino")
        .map_err(error_sistema)?
        .filter(|s| !s.trim().is_empty());
    let url_git = sincronizacion::obtener_sync_config(&conn, "url_git")
        .map_err(error_sistema)?
        .filter(|s| !s.trim().is_empty());
    let rama_git = sincronizacion::obtener_sync_config(&conn, "rama_git")
        .map_err(error_sistema)?
        .filter(|s| !s.trim().is_empty());

    let tiene_frase_paso = sesion::recuperar_frase_paso_sync().is_some();
    let tiene_credenciales_git = sesion::recuperar_credenciales_git_sync().is_some();

    let ultima_sincronizacion =
        if let (Some(ref tipo), Some(ref ruta)) = (&tipo_destino, &ruta_destino) {
            let destino_id = if tipo == "GIT" {
                let url = url_git.as_deref().unwrap_or("");
                let rama = rama_git.as_deref().unwrap_or("main");
                format!("git:{}:{}", url, rama)
            } else {
                format!("carpeta:{}", ruta)
            };
            sincronizacion::persistencia_local::obtener_ultima_sincronizacion_destino(
                &conn,
                &destino_id,
            )
            .map_err(error_sistema)?
            .or_else(|| {
                sincronizacion::obtener_sync_config(&conn, "ultima_sincronizacion")
                    .ok()
                    .flatten()
            })
        } else {
            None
        };

    Ok(ConfigSyncDto {
        tipo_destino,
        ruta_destino,
        url_git,
        rama_git,
        tiene_frase_paso,
        tiene_credenciales_git,
        ultima_sincronizacion,
    })
}

#[tauri::command]
fn desactivar_sincronizacion_multidispositivo(
    state: State<'_, AppState>,
) -> Result<(), ErrorValidacionDto> {
    sesion::borrar_frase_paso_sync().map_err(|e| error_campo("frase_paso", e))?;
    sesion::borrar_credenciales_git_sync().map_err(|e| error_campo("credenciales_git", e))?;

    let conn = state.local_db.lock().map_err(error_sistema)?;

    sincronizacion::guardar_sync_config(&conn, "tipo_destino", "").map_err(error_sistema)?;
    sincronizacion::guardar_sync_config(&conn, "ruta_destino", "").map_err(error_sistema)?;
    sincronizacion::guardar_sync_config(&conn, "url_git", "").map_err(error_sistema)?;
    sincronizacion::guardar_sync_config(&conn, "rama_git", "").map_err(error_sistema)?;

    Ok(())
}

fn mapear_error_sync(e: &str) -> ErrorValidacionDto {
    if e.contains("Las credenciales fueron rechazadas") || e.contains("AuthFailed") {
        error_campo(
            "credenciales_git",
            "Las credenciales fueron rechazadas. Actualízalas en la configuración de sincronización.",
        )
    } else if e.contains("No se pudo llegar al repositorio o a la carpeta")
        || e.contains("Unreachable")
    {
        error_campo(
            "transporte",
            "No se pudo llegar al repositorio o a la carpeta; se reintentará",
        )
    } else if e.contains("Frase de paso incorrecta o archivo dañado") {
        error_campo("cifrado", "Frase de paso incorrecta o archivo dañado")
    } else if e.starts_with("Versión de formato no soportada") {
        error_campo("formato", e)
    } else {
        error_campo("transporte", e)
    }
}

#[tauri::command]
async fn sincronizar_dispositivos(
    state: State<'_, AppState>,
) -> Result<sincronizacion::InformeSyncDto, ErrorValidacionDto> {
    let (tipo, ruta, url_git, rama_git) = {
        let conn = state.local_db.lock().map_err(error_sistema)?;
        let tipo = sincronizacion::obtener_sync_config(&conn, "tipo_destino")
            .map_err(error_sistema)?
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                error_campo(
                    "configuracion",
                    "No hay destino de sincronización configurado.",
                )
            })?;
        let ruta = sincronizacion::obtener_sync_config(&conn, "ruta_destino")
            .map_err(error_sistema)?
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| error_campo("configuracion", "Ruta de destino no configurada."))?;
        let url_git =
            sincronizacion::obtener_sync_config(&conn, "url_git").map_err(error_sistema)?;
        let rama_git =
            sincronizacion::obtener_sync_config(&conn, "rama_git").map_err(error_sistema)?;
        (tipo, ruta, url_git, rama_git)
    };

    let frase_paso = sesion::recuperar_frase_paso_sync().ok_or_else(|| {
        error_campo(
            "frase_paso",
            "Frase de paso no configurada en el llavero seguro.",
        )
    })?;
    let dispositivo = state.dispositivo.clone();

    let informe = match tipo.to_uppercase().as_str() {
        "CARPETA" => {
            let transporte = adaptadores::TransporteCarpetaCompartida::nuevo(&ruta, &dispositivo);
            let orquestador = sincronizacion::OrquestadorSincronizacion::nuevo(
                transporte,
                dispositivo,
                Some(frase_paso),
            );
            let ctx = {
                let repo = state.repo.lock().map_err(error_sistema)?;
                let conn = state.local_db.lock().map_err(error_sistema)?;
                orquestador
                    .preparar_contexto(&*repo, &conn)
                    .map_err(|e| mapear_error_sync(&e))?
            };
            let (orquestador, res) =
                tauri::async_runtime::spawn_blocking(move || -> Result<_, String> {
                    let res = orquestador.ejecutar_transporte_y_fusion(ctx)?;
                    Ok((orquestador, res))
                })
                .await
                .map_err(|e| error_sistema(format!("Fallo en tarea de sincronización: {}", e)))?
                .map_err(|e| mapear_error_sync(&e))?;

            let mut repo = state.repo.lock().map_err(error_sistema)?;
            let conn = state.local_db.lock().map_err(error_sistema)?;
            orquestador
                .confirmar_resultados(&mut *repo, &conn, res)
                .map_err(|e| mapear_error_sync(&e))?
        }
        "GIT" => {
            let credenciales = sesion::recuperar_credenciales_git_sync();
            let transporte = adaptadores::TransporteGit::nuevo_con_credenciales(
                &ruta,
                &dispositivo,
                url_git,
                rama_git,
                credenciales,
            )
            .map_err(|e| mapear_error_sync(&e))?;
            let orquestador = sincronizacion::OrquestadorSincronizacion::nuevo(
                transporte,
                dispositivo,
                Some(frase_paso),
            );
            let ctx = {
                let repo = state.repo.lock().map_err(error_sistema)?;
                let conn = state.local_db.lock().map_err(error_sistema)?;
                orquestador
                    .preparar_contexto(&*repo, &conn)
                    .map_err(|e| mapear_error_sync(&e))?
            };
            let (orquestador, res) =
                tauri::async_runtime::spawn_blocking(move || -> Result<_, String> {
                    let res = orquestador.ejecutar_transporte_y_fusion(ctx)?;
                    Ok((orquestador, res))
                })
                .await
                .map_err(|e| error_sistema(format!("Fallo en tarea de sincronización: {}", e)))?
                .map_err(|e| mapear_error_sync(&e))?;

            let mut repo = state.repo.lock().map_err(error_sistema)?;
            let conn = state.local_db.lock().map_err(error_sistema)?;
            orquestador
                .confirmar_resultados(&mut *repo, &conn, res)
                .map_err(|e| mapear_error_sync(&e))?
        }
        otro => {
            return Err(error_campo(
                "tipo_destino",
                format!("Tipo de destino desconocido: {}", otro),
            ))
        }
    };

    state.invalidar_indice_sugerencias();
    Ok(informe)
}

#[tauri::command]
fn exportar_copia_seguridad(
    state: State<'_, AppState>,
    payload: ExportarCopiaPayload,
) -> Result<usize, ErrorValidacionDto> {
    if let Some(ref f) = payload.frase_paso {
        if !f.trim().is_empty() && f.trim().len() < 12 {
            return Err(error_campo(
                "frase_paso",
                "La frase de paso debe tener al menos 12 caracteres.",
            ));
        }
    }

    let repo = state.repo.lock().map_err(error_sistema)?;
    let cifrador = CifradorXChaCha20;
    let use_case = ExportarLibroUseCase::nuevo(&*repo, &state.reloj).con_cifrador(&cifrador);

    let cfg = ConfigurarExportacionDto {
        frase_de_paso: payload.frase_paso.filter(|s| !s.trim().is_empty()),
    };

    let resultado = use_case.ejecutar(cfg).map_err(a_dto)?;

    std::fs::write(&payload.ruta_archivo, &resultado.bytes).map_err(|e| {
        error_campo(
            "archivo",
            format!("No se pudo escribir el archivo de exportación: {}", e),
        )
    })?;

    Ok(resultado.cantidad_eventos)
}

#[tauri::command]
fn importar_copia_seguridad(
    state: State<'_, AppState>,
    payload: ImportarCopiaPayload,
) -> Result<ResumenImportacionDto, ErrorValidacionDto> {
    let bytes = std::fs::read(&payload.ruta_archivo)
        .map_err(|e| error_campo("archivo", format!("No se pudo leer el archivo: {}", e)))?;

    let mut repo = state.repo.lock().map_err(error_sistema)?;
    let cifrador = CifradorXChaCha20;
    let mut use_case = ImportarLibroUseCase::nuevo(&mut *repo).con_cifrador(&cifrador);

    let dto = ImportarLibroDto {
        bytes,
        frase_de_paso: payload.frase_paso,
    };

    let resumen = use_case.ejecutar(dto).map_err(a_dto)?;
    drop(repo);
    state.invalidar_indice_sugerencias();

    Ok(ResumenImportacionDto {
        nuevos: resumen.nuevos,
        repetidos: resumen.repetidos,
        rechazados: resumen.rechazados.len(),
        motivo_rechazos: resumen
            .rechazados
            .into_iter()
            .map(|c| format!("Evento {} rechazado: {}", c.id, c.motivo))
            .collect(),
    })
}

#[tauri::command]
fn inspeccionar_copia_seguridad(
    ruta_archivo: Option<String>,
    payload: Option<InspeccionarCopiaPayload>,
) -> Result<InspeccionCopiaSeguridadDto, ErrorValidacionDto> {
    let ruta = match ruta_archivo {
        Some(r) if !r.trim().is_empty() => r,
        _ => match payload {
            Some(p) if !p.ruta_archivo.trim().is_empty() => p.ruta_archivo,
            _ => return Err(error_campo("archivo", "Ruta de archivo no suministrada")),
        },
    };

    let bytes = std::fs::read(&ruta).map_err(|e| {
        let mensaje = match e.kind() {
            std::io::ErrorKind::NotFound => {
                "El archivo de respaldo no existe en la ruta indicada.".to_string()
            }
            std::io::ErrorKind::PermissionDenied => {
                "No tienes permisos para leer el archivo de respaldo.".to_string()
            }
            _ => format!("No se pudo leer el archivo de respaldo: {}", e),
        };
        error_campo("archivo", mensaje)
    })?;

    if bytes.is_empty() {
        return Err(error_campo("archivo", "El archivo de respaldo está vacío."));
    }

    if bytes.starts_with(infraestructura::MAGIC_BYTES) {
        if bytes.len() < infraestructura::HEADER_LEN + 16 {
            return Err(error_campo(
                "cifrado",
                "El archivo cifrado está truncado o dañado.",
            ));
        }
        let version = bytes[4];
        if version != infraestructura::VERSION_SOPORTADA {
            return Err(error_campo(
                "formato",
                format!(
                    "Versión de formato no soportada (archivo tiene versión {}, aplicación soporta {})",
                    version, infraestructura::VERSION_SOPORTADA
                ),
            ));
        }
        return Ok(InspeccionCopiaSeguridadDto { cifrada: true });
    }

    let texto = std::str::from_utf8(&bytes).map_err(|_| {
        error_campo(
            "formato",
            "El archivo no es una copia de respaldo válida de Cuentas Claras.",
        )
    })?;

    let primera_linea = texto.lines().next().unwrap_or("");
    let partes: Vec<&str> = primera_linea.split('|').collect();
    if partes.len() < 3 {
        return Err(error_campo(
            "formato",
            "Formato de archivo de respaldo no reconocido.",
        ));
    }
    let version = partes[0];
    if version != "CC_EXPORT_V1" && version != "CC_BACKUP_V1" {
        if version.starts_with("CC_EXPORT_V") || version.starts_with("CC_BACKUP_V") {
            return Err(error_campo(
                "formato",
                format!("Versión de formato no soportada: {}", version),
            ));
        }
        return Err(error_campo(
            "formato",
            "Encabezado de respaldo no reconocido.",
        ));
    }

    Ok(InspeccionCopiaSeguridadDto { cifrada: false })
}

// ---------------------------------------------------------------------------
// Comandos IPC de Sugerencia Automática y Categoría de Grupo (Entrega 9: RF-INF-06, RF-LIB-07)
// Todo ocurre localmente en el dispositivo sin enviar nombres de compras ni categorías al servidor (RNF-02, INV-16).
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, serde::Deserialize)]
pub struct SugerirCategoriaPayload {
    pub texto: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfiguracionGrupoCategoriaDto {
    pub grupo_id: String,
    pub categoria_id: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigurarCategoriaGrupoPayload {
    #[serde(alias = "grupo_id")]
    pub grupo_id: String,
    #[serde(alias = "categoria_id")]
    pub categoria_id: Option<String>,
}

/// Evalúa la sugerencia automática de categoría usando el índice ligero en memoria de `AppState`.
pub fn sugerir_categoria_en_estado(
    state: &AppState,
    texto: &str,
) -> Result<Option<aplicacion::SugerenciaCategoriaDto>, ErrorValidacionDto> {
    if texto.trim().is_empty() {
        return Ok(None);
    }
    let indice = state.obtener_o_construir_indice_sugerencias()?;
    Ok(indice.sugerir(texto))
}

/// Valida y guarda localmente la categoría por defecto para las cuotas entrantes de un grupo.
pub fn configurar_categoria_grupo_en_estado(
    state: &AppState,
    grupo_id: &str,
    categoria_id: Option<&str>,
) -> Result<ConfiguracionGrupoCategoriaDto, ErrorValidacionDto> {
    let grupo_limpio = grupo_id.trim();
    if grupo_limpio.is_empty() {
        return Err(error_campo(
            "grupo_id",
            "El identificador del grupo es obligatorio.",
        ));
    }

    let cat_solicitada = match categoria_id.map(str::trim) {
        Some(c) if !c.is_empty() => c,
        _ => dominio::CATEGORIA_GRUPO_POR_DEFECTO,
    };

    let repo = state.repo.lock().map_err(error_sistema)?;
    let eventos = {
        use aplicacion::puertos::RepositorioLibro;
        repo.listar_eventos().map_err(a_dto)?
    };
    let proyectadas = aplicacion::proyectar_categorias(&eventos);

    let cat = proyectadas
        .iter()
        .find(|c| c.id == cat_solicitada)
        .ok_or_else(|| error_campo("categoria_id", "La categoría seleccionada no existe."))?;

    if cat.tipo != dominio::TipoCategoria::Gasto {
        return Err(error_campo(
            "categoria_id",
            "Solo puedes elegir categorías de gasto para las partes del grupo.",
        ));
    }
    if cat.archivada {
        return Err(error_campo(
            "categoria_id",
            "No puedes asignar una categoría archivada al grupo.",
        ));
    }

    drop(repo);
    let conn = state.local_db.lock().map_err(error_sistema)?;
    let guardada = sincronizacion::configurar_categoria_grupo(&conn, grupo_limpio, cat_solicitada)
        .map_err(error_sistema)?;

    Ok(ConfiguracionGrupoCategoriaDto {
        grupo_id: grupo_limpio.to_string(),
        categoria_id: guardada,
    })
}

/// Consulta localmente la categoría configurada para un grupo (default `'cat-otros'`).
pub fn obtener_categoria_grupo_en_estado(
    state: &AppState,
    grupo_id: &str,
) -> Result<ConfiguracionGrupoCategoriaDto, ErrorValidacionDto> {
    let grupo_limpio = grupo_id.trim();
    if grupo_limpio.is_empty() {
        return Err(error_campo(
            "grupo_id",
            "El identificador del grupo es obligatorio.",
        ));
    }
    let conn = state.local_db.lock().map_err(error_sistema)?;
    let cat =
        sincronizacion::obtener_categoria_grupo(&conn, grupo_limpio).map_err(error_sistema)?;
    Ok(ConfiguracionGrupoCategoriaDto {
        grupo_id: grupo_limpio.to_string(),
        categoria_id: cat,
    })
}

#[tauri::command]
fn sugerir_categoria(
    state: State<'_, AppState>,
    texto: Option<String>,
    payload: Option<SugerirCategoriaPayload>,
) -> Result<Option<aplicacion::SugerenciaCategoriaDto>, ErrorValidacionDto> {
    let entrada = match texto {
        Some(t) => t,
        None => payload.map(|p| p.texto).unwrap_or_default(),
    };
    sugerir_categoria_en_estado(&state, &entrada)
}

#[tauri::command]
fn configurar_categoria_grupo(
    state: State<'_, AppState>,
    grupo_id: Option<String>,
    categoria_id: Option<String>,
    payload: Option<ConfigurarCategoriaGrupoPayload>,
) -> Result<ConfiguracionGrupoCategoriaDto, ErrorValidacionDto> {
    let (gid, cid) = match grupo_id {
        Some(g) => (g, categoria_id),
        None => match payload {
            Some(p) => (p.grupo_id, p.categoria_id),
            None => (String::new(), None),
        },
    };
    configurar_categoria_grupo_en_estado(&state, &gid, cid.as_deref())
}

#[tauri::command]
fn obtener_categoria_grupo(
    state: State<'_, AppState>,
    grupo_id: String,
) -> Result<ConfiguracionGrupoCategoriaDto, ErrorValidacionDto> {
    obtener_categoria_grupo_en_estado(&state, &grupo_id)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Resolucion del directorio de datos estandar segun la plataforma (RES-05, RNF-12).
            let app_data = app.path().app_data_dir().map_err(|e| {
                Box::new(std::io::Error::other(e.to_string())) as Box<dyn std::error::Error>
            })?;

            fs::create_dir_all(&app_data)?;
            let db_path = app_data.join("cuentas_claras.db");

            let repo = RepositorioSqlite::abrir_en_archivo(&db_path).map_err(|e| {
                Box::new(std::io::Error::other(e.to_string())) as Box<dyn std::error::Error>
            })?;

            let local_conn = rusqlite::Connection::open(&db_path).map_err(|e| {
                Box::new(std::io::Error::other(e.to_string())) as Box<dyn std::error::Error>
            })?;
            local_conn
                .execute_batch(
                    "PRAGMA journal_mode = WAL;
                     PRAGMA foreign_keys = ON;
                     PRAGMA busy_timeout = 5000;",
                )
                .map_err(|e| {
                    Box::new(std::io::Error::other(e.to_string())) as Box<dyn std::error::Error>
                })?;

            sincronizacion::inicializar_tablas_locales(&local_conn).map_err(|e| {
                Box::new(std::io::Error::other(e.to_string())) as Box<dyn std::error::Error>
            })?;
            let dispositivo_id = sincronizacion::obtener_o_crear_dispositivo_id(&local_conn)
                .map_err(|e| {
                    Box::new(std::io::Error::other(e.to_string())) as Box<dyn std::error::Error>
                })?;

            let cliente_servidor = ClienteServidor::default();
            if let Some(url_guardada) = sincronizacion::obtener_url_servidor_local(&local_conn) {
                if let Err(err) = cliente_servidor.establecer_url_base(&url_guardada) {
                    eprintln!(
                        "[Servidor] URL persistida inválida ignorada: {}",
                        err.mensaje
                    );
                }
            }

            app.manage(AppState {
                repo: Mutex::new(repo),
                local_db: Mutex::new(local_conn),
                reloj: RelojSistema,
                generador_id: GeneradorIdUuid,
                dispositivo: dispositivo_id,
                cliente_servidor,
                indice_sugerencias: Mutex::new(None),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            listar_monedas,
            crear_moneda,
            cambiar_moneda_base,
            obtener_moneda_base,
            listar_cuentas,
            crear_cuenta,
            listar_categorias,
            crear_categoria,
            renombrar_categoria,
            archivar_categoria,
            eliminar_categoria,
            definir_presupuesto,
            quitar_presupuesto,
            consultar_presupuestos_mes,
            consultar_gasto_por_categoria,
            consultar_evolucion_patrimonio,
            consultar_evolucion_mensual,
            obtener_version_app,
            obtener_fecha_contable,
            registrar_movimiento,
            corregir_movimiento,
            obtener_detalle_cuenta,
            registrar_tasa,
            eliminar_tasa,
            listar_historial_tasas,
            consultar_patrimonio,
            ping_servidor,
            obtener_url_servidor,
            configurar_url_servidor,
            registrar_usuario,
            iniciar_sesion,
            obtener_sesion_activa,
            cerrar_sesion,
            buscar_usuario,
            listar_amistades,
            invitar_amigo,
            responder_invitacion_amistad,
            eliminar_amistad,
            listar_grupos,
            crear_grupo,
            invitar_miembro_grupo,
            responder_invitacion_grupo,
            obtener_grupo,
            registrar_gasto,
            previsualizar_division,
            asociar_cuenta_grupo,
            obtener_cuenta_grupo,
            listar_partes_pendientes,
            sincronizar_ahora,
            registrar_gasto_grupo_offline,
            obtener_estado_sincronizacion,
            reiniciar_cursor_sincronizacion,
            cuentas_para_grupo,
            listar_cola_offline,
            descartar_gasto_fallido,
            configurar_sincronizacion_multidispositivo,
            obtener_configuracion_sincronizacion,
            desactivar_sincronizacion_multidispositivo,
            sincronizar_dispositivos,
            exportar_copia_seguridad,
            importar_copia_seguridad,
            inspeccionar_copia_seguridad,
            sugerir_categoria,
            configurar_categoria_grupo,
            obtener_categoria_grupo
        ])
        .run(tauri::generate_context!())
        .expect("Error al ejecutar la aplicacion Tauri");
}

#[tauri::command]
fn renombrar_categoria(
    state: State<'_, AppState>,
    categoria_id: String,
    nuevo_nombre: String,
) -> Result<CategoriaDto, ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;
    let mut caso = aplicacion::casos_de_uso::RenombrarCategoriaUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );
    let resultado = caso.ejecutar(&categoria_id, &nuevo_nombre).map_err(a_dto)?;
    drop(repo);
    state.invalidar_indice_sugerencias();
    Ok(resultado)
}

#[tauri::command]
fn archivar_categoria(
    state: State<'_, AppState>,
    categoria_id: String,
) -> Result<(), ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;
    let mut caso = aplicacion::casos_de_uso::ArchivarCategoriaUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );
    caso.ejecutar(&categoria_id).map_err(a_dto)?;
    drop(repo);
    state.invalidar_indice_sugerencias();
    Ok(())
}

#[tauri::command]
fn eliminar_categoria(
    state: State<'_, AppState>,
    categoria_id: String,
) -> Result<(), ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;
    let mut caso = aplicacion::casos_de_uso::EliminarCategoriaUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );
    caso.ejecutar(&categoria_id).map_err(a_dto)?;
    drop(repo);
    state.invalidar_indice_sugerencias();
    Ok(())
}

#[tauri::command]
fn definir_presupuesto(
    state: State<'_, AppState>,
    payload: aplicacion::casos_de_uso::DefinirPresupuestoDto,
) -> Result<aplicacion::PresupuestoVigente, ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;
    let mut caso = aplicacion::casos_de_uso::DefinirPresupuestoUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );
    caso.ejecutar(payload).map_err(a_dto)
}

#[tauri::command]
fn quitar_presupuesto(
    state: State<'_, AppState>,
    payload: aplicacion::casos_de_uso::QuitarPresupuestoDto,
) -> Result<(), ErrorValidacionDto> {
    let mut repo = state.repo.lock().map_err(error_sistema)?;
    let mut caso = aplicacion::casos_de_uso::QuitarPresupuestoUseCase::nuevo(
        &mut *repo,
        &state.reloj,
        &state.generador_id,
        state.dispositivo.clone(),
    );
    caso.ejecutar(payload).map_err(a_dto)
}

#[tauri::command]
fn consultar_presupuestos_mes(
    state: State<'_, AppState>,
    anio_mes: Option<String>,
) -> Result<Vec<aplicacion::casos_de_uso::PresupuestoMesDto>, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;
    aplicacion::casos_de_uso::ConsultarPresupuestosMesUseCase::nuevo(&*repo)
        .con_reloj(&state.reloj)
        .ejecutar(anio_mes.as_deref())
        .map_err(a_dto)
}

#[tauri::command]
fn consultar_gasto_por_categoria(
    state: State<'_, AppState>,
    payload: Option<aplicacion::casos_de_uso::ConsultaGastoPorCategoriaDto>,
) -> Result<aplicacion::casos_de_uso::InformeGastoPorCategoriaDto, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;
    aplicacion::casos_de_uso::ConsultarGastoPorCategoriaUseCase::nuevo(&*repo, &state.reloj)
        .ejecutar(payload.unwrap_or_default())
        .map_err(a_dto)
}

#[tauri::command]
fn consultar_evolucion_patrimonio(
    state: State<'_, AppState>,
    payload: aplicacion::dtos::ConsultaInformeRangoDto,
) -> Result<aplicacion::dtos::EvolucionPatrimonioDto, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;
    aplicacion::casos_de_uso::ConsultarEvolucionPatrimonioUseCase::nuevo(&*repo, &state.reloj)
        .ejecutar(payload)
        .map_err(a_dto)
}

#[tauri::command]
fn consultar_evolucion_mensual(
    state: State<'_, AppState>,
    payload: aplicacion::dtos::ConsultaInformeRangoDto,
) -> Result<aplicacion::dtos::EvolucionMensualDto, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;
    aplicacion::casos_de_uso::ConsultarEvolucionMensualUseCase::nuevo(&*repo, &state.reloj)
        .ejecutar(payload)
        .map_err(a_dto)
}

#[tauri::command]
fn obtener_version_app(app: tauri::AppHandle) -> String {
    app.package_info().version.to_string()
}

/// Expone la fecha contable local ("AAAA-MM-DD") determinada por `RelojSistema`
/// para que el frontend use exactamente el mismo día y mes vigente que Rust.
#[tauri::command]
fn obtener_fecha_contable(state: State<'_, AppState>) -> String {
    use aplicacion::puertos::Reloj;
    state.reloj.fecha_contable().format("%Y-%m-%d").to_string()
}

#[cfg(test)]
mod comandos_e10_tests;

fn validar_gasto_grupo_local(
    gasto: &RegistrarGastoRemoto,
    decimales: u32,
) -> Result<(), ErrorValidacionDto> {
    if !(2..=8).contains(&decimales) {
        return Err(error_campo(
            "moneda",
            "La precisión del grupo debe estar entre 2 y 8 decimales.",
        ));
    }

    let concepto = gasto.concepto.trim();
    if concepto.is_empty() || concepto.chars().count() > 255 {
        return Err(error_campo(
            "concepto",
            "El concepto debe tener entre 1 y 255 caracteres.",
        ));
    }

    if gasto.monto <= rust_decimal::Decimal::ZERO {
        return Err(error_campo("monto", "El monto debe ser mayor a cero."));
    }
    if gasto.monto.normalize().scale() > decimales {
        return Err(error_campo(
            "monto",
            format!("El monto admite hasta {decimales} decimales."),
        ));
    }

    if gasto.fecha.len() != 10
        || chrono::NaiveDate::parse_from_str(&gasto.fecha, "%Y-%m-%d")
            .map(|fecha| fecha.format("%Y-%m-%d").to_string())
            .ok()
            .as_deref()
            != Some(gasto.fecha.as_str())
    {
        return Err(error_campo(
            "fecha",
            "La fecha debe tener el formato AAAA-MM-DD.",
        ));
    }

    if gasto.pagado_por.trim().is_empty() {
        return Err(error_campo("pagado_por", "Selecciona quién pagó el gasto."));
    }

    let datos = VistaPreviaPayload {
        monto: gasto.monto.to_string(),
        regla: gasto.regla,
        participantes: gasto
            .participantes
            .iter()
            .map(|p| vista_grupos::ParticipanteVistaPrevia {
                usuario_id: p.usuario_id.clone(),
                username: p.usuario_id.clone(),
                valor: p.valor.map(|valor| valor.to_string()),
            })
            .collect(),
    };

    let vista = vista_grupos::previsualizar_division_con_precision(&datos, decimales);
    if !vista.valida {
        return Err(error_campo(
            "participantes",
            vista
                .mensaje
                .as_deref()
                .unwrap_or("Revisa el reparto del gasto."),
        ));
    }

    Ok(())
}

fn grupo_local_para_gasto(
    state: &AppState,
    grupo_id: &str,
) -> Result<GrupoRemoto, ErrorValidacionDto> {
    let conn = state.local_db.lock().map_err(error_sistema)?;

    if let Some((json, _)) =
        sincronizacion::obtener_copia_grupo(&conn, grupo_id).map_err(error_sistema)?
    {
        let detalle: GrupoDetalleRemoto = serde_json::from_str(&json).map_err(error_sistema)?;
        if detalle.grupo.id != grupo_id {
            return Err(error_campo(
                "grupo_id",
                "La copia local no corresponde al grupo solicitado.",
            ));
        }
        return Ok(detalle.grupo);
    }

    if let Some((json, _)) =
        sincronizacion::obtener_copia_listado_grupos(&conn).map_err(error_sistema)?
    {
        let listado: ListadoGruposRemoto = serde_json::from_str(&json).map_err(error_sistema)?;
        if let Some(grupo) = listado
            .grupos
            .into_iter()
            .find(|grupo| grupo.id == grupo_id)
        {
            return Ok(grupo);
        }
    }

    Err(error_campo(
        "grupo_id",
        "Actualiza el grupo con conexión antes de guardar gastos offline.",
    ))
}

#[cfg(test)]
mod validacion_gastos_locales_tests {
    use super::*;
    use rust_decimal::Decimal;

    fn gasto_valido() -> RegistrarGastoRemoto {
        RegistrarGastoRemoto {
            concepto: "Compra de prueba".into(),
            monto: Decimal::from(10),
            fecha: "2026-12-13".into(),
            pagado_por: "ana".into(),
            regla: ReglaDivision::PartesIguales,
            participantes: vec![ParticipanteGastoRemoto {
                usuario_id: "ana".into(),
                valor: None,
            }],
        }
    }

    #[test]
    fn rechaza_datos_invalidos_antes_del_envio() {
        let mut gasto = gasto_valido();
        gasto.concepto = " ".into();
        assert!(validar_gasto_grupo_local(&gasto, 2).is_err());

        gasto = gasto_valido();
        gasto.concepto = "a".repeat(256);
        assert!(validar_gasto_grupo_local(&gasto, 2).is_err());

        for fecha in ["2026-02-30", "2026-1-01", "texto"] {
            gasto = gasto_valido();
            gasto.fecha = fecha.into();
            assert!(validar_gasto_grupo_local(&gasto, 2).is_err());
        }

        for monto in [Decimal::ZERO, Decimal::from(-1)] {
            gasto = gasto_valido();
            gasto.monto = monto;
            assert!(validar_gasto_grupo_local(&gasto, 2).is_err());
        }
    }

    #[test]
    fn rechaza_participantes_y_repartos_invalidos() {
        let mut gasto = gasto_valido();
        gasto.participantes.clear();
        assert!(validar_gasto_grupo_local(&gasto, 2).is_err());

        gasto = gasto_valido();
        gasto.participantes.push(gasto.participantes[0].clone());
        assert!(validar_gasto_grupo_local(&gasto, 2).is_err());

        gasto = gasto_valido();
        gasto.regla = ReglaDivision::Porcentajes;
        gasto.participantes[0].valor = Some(Decimal::from(95));
        assert!(validar_gasto_grupo_local(&gasto, 2).is_err());

        gasto.regla = ReglaDivision::MontosFijos;
        gasto.participantes[0].valor = Some(Decimal::from(9));
        assert!(validar_gasto_grupo_local(&gasto, 2).is_err());
    }

    #[test]
    fn respeta_precision_y_acepta_ceros_sobrantes() {
        let mut gasto = gasto_valido();
        gasto.monto = Decimal::new(1, 8);
        assert!(validar_gasto_grupo_local(&gasto, 8).is_ok());
        assert!(validar_gasto_grupo_local(&gasto, 2).is_err());
        assert!(validar_gasto_grupo_local(&gasto, 9).is_err());

        gasto.monto = Decimal::new(100_000, 4);
        assert!(validar_gasto_grupo_local(&gasto, 2).is_ok());
    }

    #[test]
    fn desbordamiento_devuelve_error_sin_panic() {
        let mut gasto = gasto_valido();
        gasto.monto = Decimal::MAX;
        gasto.regla = ReglaDivision::Porcentajes;
        gasto.participantes[0].valor = Some(Decimal::from(100));
        assert!(validar_gasto_grupo_local(&gasto, 2).is_err());
    }
}

#[cfg(test)]
mod contrato_mi07_y_mi19_tests {
    use super::*;
    use rust_decimal::Decimal;

    #[test]
    fn resultado_registro_gasto_serializa_estado_registrado_y_en_cola() {
        let registrado = ResultadoRegistroGastoDto::Registrado {
            gasto: GastoRemoto {
                id: "gasto-123".into(),
                grupo_id: "grupo-1".into(),
                concepto: "Mercado".into(),
                monto: Decimal::new(2550, 2),
                fecha: "2026-12-13".into(),
                pagado_por: "u1".into(),
                regla: ReglaDivision::PartesIguales,
                divisiones: vec![],
                creado_en: "2026-12-13T00:00:00Z".into(),
            },
        };
        let json_reg = serde_json::to_value(&registrado).unwrap();
        assert_eq!(json_reg["estado"], "registrado");
        assert_eq!(json_reg["gasto"]["id"], "gasto-123");

        let conn = rusqlite::Connection::open_in_memory().unwrap();
        sincronizacion::inicializar_tablas_locales(&conn).unwrap();
        let grupo = GrupoRemoto {
            id: "grupo-1".into(),
            nombre: "Viaje".into(),
            descripcion: None,
            moneda: "USDT".into(),
            decimales: 4,
            actividad: None,
            creado_por: "u1".into(),
            creado_en: "2026-12-13T00:00:00Z".into(),
        };
        let gasto = RegistrarGastoRemoto {
            concepto: "Peaje".into(),
            monto: Decimal::new(12500, 4),
            fecha: "2026-12-13".into(),
            pagado_por: "u1".into(),
            regla: ReglaDivision::PartesIguales,
            participantes: vec![ParticipanteGastoRemoto {
                usuario_id: "u1".into(),
                valor: None,
            }],
        };

        let en_cola = guardar_gasto_en_cola_red(&conn, "key-red-1", &grupo, &gasto).unwrap();
        let json_cola = serde_json::to_value(&en_cola).unwrap();
        assert_eq!(json_cola["estado"], "en_cola");
        let cola_id = json_cola["id"].as_str().unwrap();
        assert!(!cola_id.trim().is_empty());

        let pendientes = sincronizacion::listar_cola_offline_dtos(&conn).unwrap();
        assert_eq!(pendientes.len(), 1);
        assert_eq!(pendientes[0].id, cola_id);
        assert_eq!(pendientes[0].nombre_grupo, "Viaje");
        assert_eq!(pendientes[0].moneda, "USDT");
        assert_eq!(pendientes[0].monto_formateado, "1,2500");
    }

    #[test]
    fn configurar_sync_procesa_y_deserializa_borrar_credenciales_git() {
        let sin_flag: ConfigurarSyncPayload = serde_json::from_value(serde_json::json!({
            "tipo_destino": "GIT",
            "ruta_destino": "/tmp/repo",
            "url_git": "https://example.com/repo.git",
            "rama_git": "main",
            "frase_paso": null,
            "credenciales_git": null
        }))
        .unwrap();
        assert!(!sin_flag.borrar_credenciales_git);

        let con_flag: ConfigurarSyncPayload = serde_json::from_value(serde_json::json!({
            "tipo_destino": "GIT",
            "ruta_destino": "/tmp/repo",
            "url_git": "https://example.com/repo.git",
            "rama_git": "main",
            "frase_paso": null,
            "credenciales_git": null,
            "borrar_credenciales_git": true
        }))
        .unwrap();
        assert!(con_flag.borrar_credenciales_git);

        let mut guardado = None;
        let mut borrado = false;
        actualizar_credenciales_git_sync_con(
            None,
            true,
            |c| {
                guardado = Some(c.to_string());
                Ok(())
            },
            || {
                borrado = true;
                Ok(())
            },
        )
        .unwrap();
        assert!(guardado.is_none());
        assert!(borrado);

        let err = actualizar_credenciales_git_sync_con(
            None,
            true,
            |_| Ok(()),
            || Err("fallo keyring".into()),
        )
        .unwrap_err();
        assert_eq!(err.campo, "borrar_credenciales_git");
    }
}
