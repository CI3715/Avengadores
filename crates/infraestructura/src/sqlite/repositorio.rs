use aplicacion::errores::ErrorAplicacion;
use aplicacion::puertos::RepositorioLibro;
use dominio::EventoLibro;
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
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
            ErrorAplicacion::Repositorio(format!(
                "No fue posible abrir el archivo SQLite local: {}",
                e
            ))
        })?;

        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )
        .map_err(|e| {
            ErrorAplicacion::Repositorio(format!(
                "No fue posible configurar los PRAGMA SQLite: {}",
                e
            ))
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
            ErrorAplicacion::Repositorio(format!(
                "No fue posible inicializar SQLite en memoria: {}",
                e
            ))
        })?;

        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )
        .map_err(|e| {
            ErrorAplicacion::Repositorio(format!(
                "No fue posible configurar los PRAGMA SQLite en memoria: {}",
                e
            ))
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
            ErrorAplicacion::Repositorio(format!(
                "Fallo al adquirir bloqueo de conexion SQLite: {}",
                e
            ))
        })?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS eventos_libro (
                id TEXT PRIMARY KEY,
                tipo TEXT NOT NULL,
                timestamp TEXT NOT NULL,
                dispositivo_origen TEXT NOT NULL,
                payload TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_eventos_timestamp ON eventos_libro (timestamp);
            CREATE INDEX IF NOT EXISTS idx_eventos_tipo ON eventos_libro (tipo);

            CREATE TABLE IF NOT EXISTS sync_cursores (
                usuario_id TEXT PRIMARY KEY,
                cursor INTEGER NOT NULL CHECK (cursor >= 0)
            );

            CREATE TABLE IF NOT EXISTS sync_aplicados (
                usuario_id TEXT NOT NULL,
                evento_servidor_id TEXT NOT NULL,
                evento_local_id TEXT NOT NULL UNIQUE,
                PRIMARY KEY (usuario_id, evento_servidor_id),
                FOREIGN KEY (evento_local_id) REFERENCES eventos_libro(id)
            );

            DROP TRIGGER IF EXISTS gasto_grupo_inmutable_update;
            DROP TRIGGER IF EXISTS gasto_grupo_inmutable_delete;

            CREATE TRIGGER IF NOT EXISTS eventos_libro_inmutable_update
            BEFORE UPDATE ON eventos_libro
            BEGIN
                SELECT RAISE(ABORT, 'El libro de eventos es inmutable');
            END;

            CREATE TRIGGER IF NOT EXISTS eventos_libro_inmutable_delete
            BEFORE DELETE ON eventos_libro
            BEGIN
                SELECT RAISE(ABORT, 'El libro de eventos es inmutable');
            END;",
        )
        .map_err(|e| {
            ErrorAplicacion::Repositorio(format!(
                "Fallo al inicializar esquema y triggers SQLite: {}",
                e
            ))
        })?;

        Ok(())
    }

    /// Retorna una referencia al mutex de la conexión SQLite subyacente dentro del crate.
    pub(crate) fn conexion_mutex(&self) -> &Mutex<Connection> {
        &self.conn
    }

    /// Retorna una huella ligera `(max_rowid, cantidad)` del libro de eventos para invalidación reactiva de cachés.
    pub fn huella_eventos(&self) -> Result<(i64, usize), ErrorAplicacion> {
        let conn = self.conn.lock().map_err(|e| {
            ErrorAplicacion::Repositorio(format!(
                "Fallo al adquirir bloqueo de conexion SQLite: {}",
                e
            ))
        })?;
        conn.query_row(
            "SELECT COALESCE(MAX(rowid), 0), COUNT(*) FROM eventos_libro;",
            [],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)? as usize)),
        )
        .map_err(|e| {
            ErrorAplicacion::Repositorio(format!("Error consultando huella de eventos: {}", e))
        })
    }

    /// Cuenta la cantidad de eventos de un tipo específico sin cargar todos los payloads en RAM.
    pub fn contar_eventos_por_tipo(&self, tipo: &str) -> Result<usize, ErrorAplicacion> {
        let conn = self.conn.lock().map_err(|e| {
            ErrorAplicacion::Repositorio(format!(
                "Fallo al adquirir bloqueo de conexion SQLite: {}",
                e
            ))
        })?;
        conn.query_row(
            "SELECT COUNT(*) FROM eventos_libro WHERE tipo = ?1;",
            params![tipo],
            |row| row.get::<_, i64>(0).map(|c| c as usize),
        )
        .map_err(|e| {
            ErrorAplicacion::Repositorio(format!("Error contando eventos por tipo: {}", e))
        })
    }
}

impl RepositorioLibro for RepositorioSqlite {
    /// Persiste un evento en la tabla inmutable verificando colisiones de identidad.
    /// Si el identificador ya existe con el mismo contenido retorna Ok(()) (idempotencia INV-13);
    /// si existe con contenido distinto, rechaza la operación con error de validación.
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion> {
        let id_str = evento.id().to_string();
        let tipo_str = evento.tipo_str();
        let timestamp_str = evento.timestamp().to_rfc3339();
        let dispositivo = evento.dispositivo_origen();
        let payload_json = serde_json::to_string(evento).map_err(|e| {
            ErrorAplicacion::Repositorio(format!(
                "Error serializando payload del evento {}: {}",
                id_str, e
            ))
        })?;

        let mut conn = self.conn.lock().map_err(|e| {
            ErrorAplicacion::Repositorio(format!(
                "Fallo al adquirir bloqueo de conexion SQLite: {}",
                e
            ))
        })?;

        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| {
                ErrorAplicacion::Repositorio(format!(
                    "Error iniciando transaccion para guardar evento: {}",
                    e
                ))
            })?;

        let existente_payload: Option<String> = tx
            .query_row(
                "SELECT payload FROM eventos_libro WHERE id = ?1;",
                params![&id_str],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| {
                ErrorAplicacion::Repositorio(format!(
                    "Error verificando unicidad del evento {} en SQLite: {}",
                    id_str, e
                ))
            })?;

        if let Some(payload) = existente_payload {
            let existente: EventoLibro = serde_json::from_str(&payload).map_err(|e| {
                ErrorAplicacion::Repositorio(format!(
                    "Corrupcion detectada en payload existente del evento {}: {}",
                    id_str, e
                ))
            })?;
            if &existente == evento {
                return Ok(());
            }
            return Err(ErrorAplicacion::Validacion {
                campo: "evento",
                mensaje: format!(
                    "Colisión de identidad para el evento {}: ya existe con datos distintos",
                    id_str
                ),
            });
        }

        tx.execute(
            "INSERT INTO eventos_libro (id, tipo, timestamp, dispositivo_origen, payload)
             VALUES (?1, ?2, ?3, ?4, ?5);",
            params![id_str, tipo_str, timestamp_str, dispositivo, payload_json],
        )
        .map_err(|e| {
            ErrorAplicacion::Repositorio(format!(
                "Error ejecutando insercion de evento en SQLite: {}",
                e
            ))
        })?;

        tx.commit().map_err(|e| {
            ErrorAplicacion::Repositorio(format!(
                "Error confirmando insercion de evento en SQLite: {}",
                e
            ))
        })?;

        Ok(())
    }

    /// Recupera la secuencia completa de eventos registrados, ordenada cronologicamente.
    /// A partir de esta coleccion, la capa de aplicacion calcula el estado proyectado de las cuentas.
    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion> {
        let conn = self.conn.lock().map_err(|e| {
            ErrorAplicacion::Repositorio(format!(
                "Fallo al adquirir bloqueo de conexion SQLite: {}",
                e
            ))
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
            let evento_deserializado: EventoLibro =
                serde_json::from_str(&payload).map_err(|e| {
                    ErrorAplicacion::Repositorio(format!(
                        "Corrupcion detectada en payload JSON del libro: {}",
                        e
                    ))
                })?;
            eventos.push(evento_deserializado);
        }

        dominio::ordenar_eventos_canonicamente(&mut eventos);
        Ok(eventos)
    }

    /// Verifica si ya existe una cuenta registrada con el nombre provisto filtrando por tipo en SQL.
    /// Realiza una comparacion insensible a mayusculas y minusculas (case-insensitive)
    /// normalizando cadenas segun la regla de negocio del dominio.
    fn existe_cuenta_con_nombre(&self, nombre: &str) -> Result<bool, ErrorAplicacion> {
        let conn = self.conn.lock().map_err(|e| {
            ErrorAplicacion::Repositorio(format!(
                "Fallo al adquirir bloqueo de conexion SQLite: {}",
                e
            ))
        })?;

        let nombre_normalizado = nombre.trim().to_lowercase();
        let mut stmt = conn
            .prepare("SELECT payload FROM eventos_libro WHERE tipo = 'CuentaCreada';")
            .map_err(|e| {
                ErrorAplicacion::Repositorio(format!("Error compilando consulta de cuentas: {}", e))
            })?;

        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| {
                ErrorAplicacion::Repositorio(format!("Error al iterar cuentas en SQLite: {}", e))
            })?;

        for row in rows {
            let payload = row.map_err(|e| {
                ErrorAplicacion::Repositorio(format!("Error extrayendo cuenta de SQLite: {}", e))
            })?;
            let evento: EventoLibro = serde_json::from_str(&payload).map_err(|e| {
                ErrorAplicacion::Repositorio(format!(
                    "Corrupcion detectada en payload JSON de cuenta: {}",
                    e
                ))
            })?;
            if let EventoLibro::CuentaCreada(cuenta) = evento {
                if cuenta.nombre.trim().to_lowercase() == nombre_normalizado {
                    return Ok(true);
                }
            }
        }

        Ok(false)
    }
}

#[path = "sincronizacion.rs"]
mod sincronizacion;
