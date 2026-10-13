use aplicacion::errores::ErrorAplicacion;
use aplicacion::puertos::RepositorioLibro;
use dominio::EventoLibro;
use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;

/// Adaptador de infraestructura para el almacenamiento local del libro en SQLite embebido.
/// Envuelve la conexion en un Mutex para proveer seguridad en entornos concurrentes (Send + Sync),
/// satisfaciendo los requerimientos de puertos de aplicacion y el gestor de estado de Tauri.
pub struct RepositorioSqlite {
    conn: Mutex<Connection>,
}

impl RepositorioSqlite {
    /// Inicializa una conexion a un archivo SQLite en la ruta provista y asegura la existencia del esquema.
    /// La ruta debe provenir del directorio estandar de datos de la aplicacion (app_data_dir).
    pub fn abrir_en_archivo<P: AsRef<Path>>(ruta: P) -> Result<Self, ErrorAplicacion> {
        let conn = Connection::open(ruta).map_err(|e| {
            ErrorAplicacion::Repositorio(format!("No fue posible abrir el archivo SQLite local: {}", e))
        })?;

        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.inicializar_tablas()?;
        Ok(repo)
    }

    /// Inicializa una conexion efimera en memoria RAM, util para ejecucion de pruebas automatizadas
    /// aisladas del sistema de archivos.
    pub fn abrir_en_memoria() -> Result<Self, ErrorAplicacion> {
        let conn = Connection::open_in_memory().map_err(|e| {
            ErrorAplicacion::Repositorio(format!("No fue posible inicializar SQLite en memoria: {}", e))
        })?;

        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.inicializar_tablas()?;
        Ok(repo)
    }

    /// Ejecuta la definicion del esquema de datos (DDL).
    /// El libro se modela como una secuencia inmutable de eventos (Event Sourcing).
    /// La clave primaria en la columna 'id' respalda la propiedad de idempotencia (INV-13).
    pub fn inicializar_tablas(&self) -> Result<(), ErrorAplicacion> {
        let conn = self.conn.lock().map_err(|e| {
            ErrorAplicacion::Repositorio(format!("Fallo al adquirir bloqueo de conexion SQLite: {}", e))
        })?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS eventos_libro (
                id TEXT PRIMARY KEY,
                tipo TEXT NOT NULL,
                timestamp TEXT NOT NULL,
                dispositivo_origen TEXT NOT NULL,
                payload TEXT NOT NULL
            );",
            [],
        )
        .map_err(|e| {
            ErrorAplicacion::Repositorio(format!("Fallo al crear la tabla eventos_libro: {}", e))
        })?;

        // Indice secundario sobre la marca temporal para garantizar orden determinista
        // al reconstruir las proyecciones de cuentas.
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_eventos_timestamp ON eventos_libro (timestamp);",
            [],
        )
        .map_err(|e| {
            ErrorAplicacion::Repositorio(format!("Fallo al indexar eventos por marca temporal: {}", e))
        })?;

        Ok(())
    }
}

impl RepositorioLibro for RepositorioSqlite {
    /// Persiste un evento en la tabla inmutable.
    /// Aplica la clausula ON CONFLICT(id) DO NOTHING para garantizar que un evento
    /// duplicado no altere el estado ni dispare fallos de ejecucion (Invariante INV-13).
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion> {
        let id_str = evento.id().to_string();
        let tipo_str = match evento {
            EventoLibro::CuentaCreada(_) => "CuentaCreada",
        };
        let timestamp_str = evento.timestamp().to_rfc3339();
        let dispositivo = evento.dispositivo_origen();
        let payload_json = serde_json::to_string(evento).map_err(|e| {
            ErrorAplicacion::Repositorio(format!("Error serializando payload del evento {}: {}", id_str, e))
        })?;

        let conn = self.conn.lock().map_err(|e| {
            ErrorAplicacion::Repositorio(format!("Fallo al adquirir bloqueo de conexion SQLite: {}", e))
        })?;

        conn.execute(
            "INSERT INTO eventos_libro (id, tipo, timestamp, dispositivo_origen, payload)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO NOTHING;",
            params![id_str, tipo_str, timestamp_str, dispositivo, payload_json],
        )
        .map_err(|e| {
            ErrorAplicacion::Repositorio(format!("Error ejecutando insercion de evento en SQLite: {}", e))
        })?;

        Ok(())
    }

    /// Recupera la secuencia completa de eventos registrados, ordenada cronologicamente.
    /// A partir de esta coleccion, la capa de aplicacion calcula el estado proyectado de las cuentas.
    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion> {
        let conn = self.conn.lock().map_err(|e| {
            ErrorAplicacion::Repositorio(format!("Fallo al adquirir bloqueo de conexion SQLite: {}", e))
        })?;

        let mut stmt = conn
            .prepare("SELECT payload FROM eventos_libro ORDER BY timestamp ASC;")
            .map_err(|e| {
                ErrorAplicacion::Repositorio(format!("Error compilando consulta de eventos: {}", e))
            })?;

        let rows = stmt
            .query_map([], |row| {
                let payload: String = row.get(0)?;
                Ok(payload)
            })
            .map_err(|e| {
                ErrorAplicacion::Repositorio(format!("Error al iterar el cursor de eventos: {}", e))
            })?;

        let mut eventos = Vec::new();
        for row in rows {
            let payload = row.map_err(|e| {
                ErrorAplicacion::Repositorio(format!("Error extrayendo registro de evento: {}", e))
            })?;
            let evento_deserializado: EventoLibro = serde_json::from_str(&payload).map_err(|e| {
                ErrorAplicacion::Repositorio(format!("Corrupcion detectada en payload JSON del libro: {}", e))
            })?;
            eventos.push(evento_deserializado);
        }

        Ok(eventos)
    }

    /// Verifica si ya existe una cuenta registrada con el nombre provisto.
    /// Realiza una comparacion insensible a mayusculas y minusculas (case-insensitive)
    /// normalizando cadenas segun la regla de negocio del dominio.
    fn existe_cuenta_con_nombre(&self, nombre: &str) -> Result<bool, ErrorAplicacion> {
        let eventos = self.listar_eventos()?;
        let nombre_normalizado = nombre.trim().to_lowercase();

        for evento in eventos {
            match evento {
                EventoLibro::CuentaCreada(cuenta) => {
                    if cuenta.nombre.trim().to_lowercase() == nombre_normalizado {
                        return Ok(true);
                    }
                }
            }
        }

        Ok(false)
    }
}
