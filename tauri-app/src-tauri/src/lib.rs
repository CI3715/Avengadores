use std::fs;
use std::sync::Mutex;
use tauri::{Manager, State};

use aplicacion::casos_de_uso::{
    ConsultarPatrimonioUseCase, CorregirMovimientoUseCase, CrearCategoriaUseCase, CrearCuentaCmd,
    CrearCuentaUseCase, ListarCategoriasUseCase, ListarCuentasUseCase,
    ObtenerDetalleCuentaUseCase, RegistrarMovimientoUseCase, RegistrarTasaUseCase,
};
use aplicacion::dtos::{
    CambiarMonedaBaseDto, CategoriaDto, CorregirMovimientoDto, CrearCategoriaDto, CrearMonedaDto,
    CuentaDto, DetalleCuentaDto, EliminarTasaDto, ErrorValidacionDto, MonedaDto,
    MovimientoDetalleDto, PatrimonioDto, RegistrarMovimientoDto, RegistrarTasaDto,
    ResumenCuentasDto, TasaDto,
};
use aplicacion::puertos::RepositorioLibro;
use aplicacion::ErrorAplicacion;
use infraestructura::{GeneradorIdUuid, RelojSistema, RepositorioSqlite};

/// Contenedor de estado global para la ejecucion de la aplicacion de escritorio Tauri.
/// Gestiona la instancia del repositorio SQLite enlazada al sistema de archivos local
/// y los adaptadores de reloj y generador de identificadores unicos.
pub struct AppState {
    pub repo: Mutex<RepositorioSqlite>,
    pub reloj: RelojSistema,
    pub generador_id: GeneradorIdUuid,
    pub dispositivo: String,
}

/// Estructura de transferencia de datos enviada desde el cliente frontend para registrar una cuenta.
#[derive(Debug, serde::Deserialize)]
pub struct CrearCuentaPayload {
    pub nombre: String,
    pub tipo: String,
    pub moneda: String,
    pub saldo_inicial: rust_decimal::Decimal,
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
    let repo = state.repo.lock().map_err(error_sistema)?;

    let mut resultado: Vec<MonedaDto> = dominio::catalogo_base()
        .into_iter()
        .map(|m| MonedaDto {
            codigo: m.codigo.as_str().to_string(),
            nombre: m.nombre,
            simbolo: m.simbolo,
            decimales: m.decimales,
            es_de_fabrica: true,
        })
        .collect();

    let personalizadas = repo.listar_monedas_personalizadas().map_err(a_dto)?;

    for p in personalizadas {
        resultado.push(MonedaDto {
            codigo: p.codigo,
            nombre: p.nombre,
            simbolo: p.simbolo,
            decimales: p.decimales,
            es_de_fabrica: false,
        });
    }

    Ok(resultado)
}

/// Comando IPC para registrar una nueva moneda personalizada en el libro (RF-CAM-01, INV-13).
#[tauri::command]
fn crear_moneda(
    state: State<'_, AppState>,
    payload: CrearMonedaDto,
) -> Result<MonedaDto, ErrorValidacionDto> {
    let codigo = payload.codigo.trim().to_uppercase();
    if codigo.is_empty() {
        return Err(error_campo("codigo", "El código de la moneda no puede estar vacío."));
    }
    if codigo.len() > 10 {
        return Err(error_campo("codigo", "El código de la moneda no puede exceder 10 caracteres."));
    }
    let nombre = payload.nombre.trim().to_string();
    if nombre.is_empty() {
        return Err(error_campo("nombre", "El nombre de la moneda no puede estar vacío."));
    }
    let simbolo = payload.simbolo.trim().to_string();
    if simbolo.is_empty() {
        return Err(error_campo("simbolo", "El símbolo de la moneda no puede estar vacío."));
    }

    let mut repo = state.repo.lock().map_err(error_sistema)?;

    let base_coins = ["VES", "USD", "EUR", "USDT"];
    if base_coins.contains(&codigo.as_str()) {
        return Err(error_campo(
            "codigo",
            format!("La moneda '{}' ya existe en el catálogo base de fábrica.", codigo),
        ));
    }

    let personalizadas = repo.listar_monedas_personalizadas().map_err(a_dto)?;

    if personalizadas.iter().any(|m| m.codigo.trim().to_uppercase() == codigo) {
        return Err(error_campo(
            "codigo",
            format!("Ya existe una moneda personalizada registrada con el código '{}'.", codigo),
        ));
    }

    let moneda_id = uuid::Uuid::new_v4();
    let timestamp = chrono::Utc::now();

    let evento = dominio::EventoLibro::MonedaCreada(dominio::MonedaCreada {
        id: moneda_id,
        codigo: codigo.clone(),
        nombre: nombre.clone(),
        simbolo: simbolo.clone(),
        decimales: payload.decimales,
        timestamp,
        dispositivo_origen: state.dispositivo.clone(),
    });

    repo.guardar_evento(&evento).map_err(a_dto)?;

    Ok(MonedaDto {
        codigo,
        nombre,
        simbolo,
        decimales: payload.decimales,
        es_de_fabrica: false,
    })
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
fn listar_categorias(state: State<'_, AppState>) -> Result<Vec<CategoriaDto>, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;

    let use_case = ListarCategoriasUseCase::nuevo(&*repo);
    use_case.ejecutar().map_err(a_dto)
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

    use_case.ejecutar(payload.into()).map_err(a_dto)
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

    use_case.ejecutar(payload.into()).map_err(a_dto)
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

    use_case.ejecutar(payload.into()).map_err(a_dto)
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

    let tasa_id = uuid::Uuid::parse_str(&payload.tasa_id)
        .map_err(|_| error_campo("tasa_id", "El identificador de la tasa no es válido."))?;

    let evento = dominio::EventoLibro::TasaEliminada(dominio::TasaEliminada {
        id: uuid::Uuid::new_v4(),
        timestamp: chrono::Utc::now(),
        dispositivo_origen: state.dispositivo.clone(),
        tasa_id,
    });

    repo.guardar_evento(&evento).map_err(a_dto)
}

/// Comando IPC para listar las tasas de cambio activas del libro (RF-CAM-03, RF-CAM-06).
#[tauri::command]
fn listar_historial_tasas(
    state: State<'_, AppState>,
    par: Option<String>,
) -> Result<Vec<TasaDto>, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;

    let tasas_activas = repo.listar_tasas_activas().map_err(a_dto)?;

    let mut dtos: Vec<TasaDto> = tasas_activas
        .into_iter()
        .map(|t| TasaDto {
            id: t.id.to_string(),
            moneda_origen: t.moneda_origen,
            moneda_destino: t.moneda_destino,
            valor: t.valor,
            fecha: t.fecha,
            fuente: t.fuente,
            fecha_registro: t.timestamp.to_rfc3339(),
        })
        .collect();

    if let Some(filtro_par) = par {
        let partes: Vec<&str> = filtro_par.split(&['/', '-'][..]).collect();
        if partes.len() == 2 {
            let o = partes[0].trim().to_uppercase();
            let d = partes[1].trim().to_uppercase();
            dtos.retain(|t| {
                (t.moneda_origen.to_uppercase() == o && t.moneda_destino.to_uppercase() == d)
                    || (t.moneda_origen.to_uppercase() == d && t.moneda_destino.to_uppercase() == o)
            });
        }
    }

    Ok(dtos)
}

/// Comando IPC para cambiar la moneda base del libro (RF-CAM-02, INV-13).
#[tauri::command]
fn cambiar_moneda_base(
    state: State<'_, AppState>,
    payload: CambiarMonedaBaseDto,
) -> Result<(), ErrorValidacionDto> {
    let nueva_base = payload.nueva_moneda_base.trim().to_uppercase();
    if nueva_base.is_empty() {
        return Err(error_campo("moneda_base", "La moneda base no puede estar vacía."));
    }

    let mut repo = state.repo.lock().map_err(error_sistema)?;

    // Validar que la moneda exista en el catálogo de fábrica o personalizadas
    let base_coins = ["VES", "USD", "EUR", "USDT"];
    let mut valida = base_coins.contains(&nueva_base.as_str());

    if !valida {
        let personalizadas = repo.listar_monedas_personalizadas().map_err(a_dto)?;
        if personalizadas.iter().any(|m| m.codigo.trim().to_uppercase() == nueva_base) {
            valida = true;
        }
    }

    if !valida {
        return Err(error_campo(
            "moneda_base",
            format!("La moneda '{}' no existe en el catálogo del sistema.", nueva_base),
        ));
    }

    let evento = dominio::EventoLibro::MonedaBaseCambiada(dominio::MonedaBaseCambiada {
        id: uuid::Uuid::new_v4(),
        nueva_moneda_base: nueva_base,
        timestamp: chrono::Utc::now(),
        dispositivo_origen: state.dispositivo.clone(),
    });

    repo.guardar_evento(&evento).map_err(a_dto)
}

/// Comando IPC para consultar la moneda base activa del libro (RF-CAM-02).
#[tauri::command]
fn obtener_moneda_base(state: State<'_, AppState>) -> Result<String, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;

    repo.obtener_moneda_base().map_err(a_dto)
}

/// Comando IPC para consultar el patrimonio consolidado del usuario (RF-CAM-04, ESC-01).
#[tauri::command]
fn consultar_patrimonio(
    state: State<'_, AppState>,
    fecha: Option<chrono::NaiveDate>,
) -> Result<PatrimonioDto, ErrorValidacionDto> {
    let repo = state.repo.lock().map_err(error_sistema)?;

    let use_case = ConsultarPatrimonioUseCase::nuevo(&*repo);
    use_case.ejecutar(fecha).map_err(a_dto)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Resolucion del directorio de datos estandar segun la plataforma (RES-05, RNF-12).
            let app_data = app
                .path()
                .app_data_dir()
                .map_err(|e| Box::new(std::io::Error::other(e.to_string())) as Box<dyn std::error::Error>)?;

            fs::create_dir_all(&app_data)?;
            let db_path = app_data.join("cuentas_claras.db");

            let repo = RepositorioSqlite::abrir_en_archivo(db_path)
                .map_err(|e| Box::new(std::io::Error::other(e.to_string())) as Box<dyn std::error::Error>)?;

            app.manage(AppState {
                repo: Mutex::new(repo),
                reloj: RelojSistema,
                generador_id: GeneradorIdUuid,
                dispositivo: "desktop-app".to_string(),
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
            registrar_movimiento,
            corregir_movimiento,
            obtener_detalle_cuenta,
            registrar_tasa,
            eliminar_tasa,
            listar_historial_tasas,
            consultar_patrimonio
        ])
        .run(tauri::generate_context!())
        .expect("Error al ejecutar la aplicacion Tauri");
}
