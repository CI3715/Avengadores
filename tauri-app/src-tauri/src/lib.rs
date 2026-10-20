use std::fs;
use std::sync::Mutex;
use tauri::{Manager, State};

use aplicacion::casos_de_uso::{
    CrearCuentaCmd, CrearCuentaUseCase, ListarCuentasUseCase, ListarMonedasUseCase,
};
use aplicacion::dtos::{
    CategoriaDto, CorregirMovimientoDto, CrearCategoriaDto, CuentaDto, DetalleCuentaDto,
    MonedaDto, MovimientoDetalleDto, RegistrarMovimientoDto, ResumenCuentasDto,
};
use aplicacion::puertos::RepositorioLibro;
use dominio::catalogo_categorias_base;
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

/// Comando IPC para consultar el catalogo de monedas soportadas por el sistema (RF-CAM-01).
#[tauri::command]
fn listar_monedas() -> Result<Vec<MonedaDto>, String> {
    let use_case = ListarMonedasUseCase::nuevo();
    Ok(use_case.ejecutar())
}

/// Comando IPC para consultar las cuentas existentes y los subtotales por moneda (RF-LIB-01, INV-02).
#[tauri::command]
fn listar_cuentas(state: State<'_, AppState>) -> Result<ResumenCuentasDto, String> {
    let repo = state
        .repo
        .lock()
        .map_err(|e| format!("Fallo al bloquear el repositorio: {}", e))?;

    let use_case = ListarCuentasUseCase::nuevo(&*repo);

    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| use_case.ejecutar()))
        .map_err(|_| {
            "El caso de uso ListarCuentas se encuentra en desarrollo en la capa de aplicacion."
                .to_string()
        })?
        .map_err(|e| e.to_string())
}

/// Comando IPC para crear una nueva cuenta financiera en el libro inmutable (RF-SOC-03).
#[tauri::command]
fn crear_cuenta(
    state: State<'_, AppState>,
    payload: CrearCuentaPayload,
) -> Result<CuentaDto, String> {
    let mut repo = state
        .repo
        .lock()
        .map_err(|e| format!("Fallo al bloquear el repositorio: {}", e))?;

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

    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| use_case.ejecutar(cmd)))
        .map_err(|_| {
            "El caso de uso CrearCuenta se encuentra en desarrollo en la capa de aplicacion."
                .to_string()
        })?
        .map_err(|e| e.to_string())
}

/// Comando IPC para consultar el catálogo de categorías (base + personalizadas) (RF-LIB-07).
#[tauri::command]
fn listar_categorias(state: State<'_, AppState>) -> Result<Vec<CategoriaDto>, String> {
    let repo = state
        .repo
        .lock()
        .map_err(|e| format!("Fallo al bloquear el repositorio: {}", e))?;

    let mut categorias: Vec<CategoriaDto> = catalogo_categorias_base()
        .into_iter()
        .map(|c| CategoriaDto {
            id: c.id,
            nombre: c.nombre,
            es_personalizada: c.es_personalizada,
        })
        .collect();

    // Agregar categorías personalizadas almacenadas en eventos
    if let Ok(eventos) = repo.listar_eventos() {
        for evento in eventos {
            if let dominio::EventoLibro::CategoriaCreada(cat) = evento {
                categorias.push(CategoriaDto {
                    id: cat.id.to_string(),
                    nombre: cat.nombre,
                    es_personalizada: true,
                });
            }
        }
    }

    Ok(categorias)
}

/// Comando IPC para crear una categoría personalizada (RF-LIB-07).
#[tauri::command]
fn crear_categoria(
    state: State<'_, AppState>,
    payload: CrearCategoriaDto,
) -> Result<CategoriaDto, String> {
    let mut repo = state
        .repo
        .lock()
        .map_err(|e| format!("Fallo al bloquear el repositorio: {}", e))?;

    let nombre_trim = payload.nombre.trim();
    if nombre_trim.is_empty() {
        return Err("El nombre de la categoría no puede estar vacío.".to_string());
    }

    // Verificar si ya existe entre las base o personalizadas (case-insensitive)
    let base = catalogo_categorias_base();
    if base.iter().any(|c| c.nombre.trim().eq_ignore_ascii_case(nombre_trim)) {
        return Err(format!("Ya existe una categoría base con el nombre '{}'.", nombre_trim));
    }

    let eventos = repo.listar_eventos().map_err(|e| e.to_string())?;
    for evento in &eventos {
        if let dominio::EventoLibro::CategoriaCreada(cat) = evento {
            if cat.nombre.trim().eq_ignore_ascii_case(nombre_trim) {
                return Err(format!("Ya existe una categoría personalizada con el nombre '{}'.", nombre_trim));
            }
        }
    }

    let cat_id = uuid::Uuid::new_v4();
    let evento = dominio::EventoLibro::CategoriaCreada(dominio::CategoriaCreada {
        id: cat_id,
        nombre: nombre_trim.to_string(),
        timestamp: chrono::Utc::now(),
        dispositivo_origen: state.dispositivo.clone(),
    });

    repo.guardar_evento(&evento).map_err(|e| e.to_string())?;

    Ok(CategoriaDto {
        id: cat_id.to_string(),
        nombre: nombre_trim.to_string(),
        es_personalizada: true,
    })
}

/// Comando IPC para registrar un gasto o ingreso (RF-LIB-03, RF-LIB-04).
#[tauri::command]
fn registrar_movimiento(
    _state: State<'_, AppState>,
    _payload: RegistrarMovimientoDto,
) -> Result<MovimientoDetalleDto, String> {
    Err("El caso de uso RegistrarMovimiento se encuentra en desarrollo en la capa de aplicación.".to_string())
}

/// Comando IPC para corregir un movimiento previo mediante ajuste delta (RF-LIB-06).
#[tauri::command]
fn corregir_movimiento(
    _state: State<'_, AppState>,
    _payload: CorregirMovimientoDto,
) -> Result<MovimientoDetalleDto, String> {
    Err("El caso de uso CorregirMovimiento se encuentra en desarrollo en la capa de aplicación.".to_string())
}

/// Comando IPC para obtener el saldo actual y el desglose de movimientos de una cuenta (RF-LIB-09).
#[tauri::command]
fn obtener_detalle_cuenta(
    _state: State<'_, AppState>,
    _cuenta_id: String,
) -> Result<DetalleCuentaDto, String> {
    Err("El caso de uso ObtenerDetalleCuenta se encuentra en desarrollo en la capa de aplicación.".to_string())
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
                .map_err(|e| Box::new(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())) as Box<dyn std::error::Error>)?;

            fs::create_dir_all(&app_data)?;
            let db_path = app_data.join("cuentas_claras.db");

            let repo = RepositorioSqlite::abrir_en_archivo(db_path)
                .map_err(|e| Box::new(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())) as Box<dyn std::error::Error>)?;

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
            listar_cuentas,
            crear_cuenta,
            listar_categorias,
            crear_categoria,
            registrar_movimiento,
            corregir_movimiento,
            obtener_detalle_cuenta
        ])
        .run(tauri::generate_context!())
        .expect("Error al ejecutar la aplicacion Tauri");
}
