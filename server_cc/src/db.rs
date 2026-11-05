use rusqlite::{params, Connection, OptionalExtension, Result};
use std::sync::{Arc, Mutex};

/// Tipo de contenedor para la conexión compartida thread-safe a SQLite en Axum.
pub type DbPool = Arc<Mutex<Connection>>;

/// Representación en base de datos de un usuario en el servidor central.
///
/// Invariante INV-16 / RES-02: Esta estructura y la tabla asociada solo gestionan
/// la identidad social y credenciales del usuario. El servidor jamás almacena
/// cuentas, saldos, movimientos, tasas ni categorías personales.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsuarioDb {
    pub id: String,
    pub username: String,
    pub nombre_visible: String,
    pub correo_normalizado: String,
    pub correo_original: String,
    pub password_hash: String,
    pub creado_en: String,
}

/// Inicializa la base de datos de SQLite para el servidor central y aplica el DDL.
pub fn inicializar_db(ruta: &str) -> Result<DbPool> {
    let conn = Connection::open(ruta)?;

    // Configuración de rendimiento y restricciones
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA journal_mode = WAL;
         CREATE TABLE IF NOT EXISTS usuarios (
             id TEXT PRIMARY KEY,
             username TEXT NOT NULL UNIQUE,
             nombre_visible TEXT NOT NULL,
             correo_normalizado TEXT NOT NULL UNIQUE,
             correo_original TEXT NOT NULL,
             password_hash TEXT NOT NULL,
             creado_en TEXT NOT NULL
         );",
    )?;

    Ok(Arc::new(Mutex::new(conn)))
}

/// Inserta un nuevo usuario en la base de datos.
/// Retorna `rusqlite::Error` si ocurre una colisión de clave única (username o correo).
pub fn insertar_usuario(pool: &DbPool, usuario: &UsuarioDb) -> Result<()> {
    let conn = pool.lock().expect("Error al adquirir bloqueo de BD");
    conn.execute(
        "INSERT INTO usuarios (id, username, nombre_visible, correo_normalizado, correo_original, password_hash, creado_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            usuario.id,
            usuario.username,
            usuario.nombre_visible,
            usuario.correo_normalizado,
            usuario.correo_original,
            usuario.password_hash,
            usuario.creado_en
        ],
    )?;
    Ok(())
}

/// Busca un usuario por su nombre de usuario exacto (case-sensitive según especificación).
pub fn buscar_por_username(pool: &DbPool, username: &str) -> Result<Option<UsuarioDb>> {
    let conn = pool.lock().expect("Error al adquirir bloqueo de BD");
    let mut stmt = conn.prepare(
        "SELECT id, username, nombre_visible, correo_normalizado, correo_original, password_hash, creado_en
         FROM usuarios WHERE username = ?1",
    )?;

    stmt.query_row(params![username], mapear_fila_usuario)
        .optional()
}

/// Busca un usuario por su correo normalizado (en minúsculas para unicidad case-insensitive).
pub fn buscar_por_correo(pool: &DbPool, correo_normalizado: &str) -> Result<Option<UsuarioDb>> {
    let conn = pool.lock().expect("Error al adquirir bloqueo de BD");
    let mut stmt = conn.prepare(
        "SELECT id, username, nombre_visible, correo_normalizado, correo_original, password_hash, creado_en
         FROM usuarios WHERE correo_normalizado = ?1",
    )?;

    stmt.query_row(params![correo_normalizado], mapear_fila_usuario)
        .optional()
}

/// Busca un usuario por su identificador único (UUID).
pub fn buscar_por_id(pool: &DbPool, id: &str) -> Result<Option<UsuarioDb>> {
    let conn = pool.lock().expect("Error al adquirir bloqueo de BD");
    let mut stmt = conn.prepare(
        "SELECT id, username, nombre_visible, correo_normalizado, correo_original, password_hash, creado_en
         FROM usuarios WHERE id = ?1",
    )?;

    stmt.query_row(params![id], mapear_fila_usuario)
        .optional()
}

fn mapear_fila_usuario(row: &rusqlite::Row) -> Result<UsuarioDb> {
    Ok(UsuarioDb {
        id: row.get(0)?,
        username: row.get(1)?,
        nombre_visible: row.get(2)?,
        correo_normalizado: row.get(3)?,
        correo_original: row.get(4)?,
        password_hash: row.get(5)?,
        creado_en: row.get(6)?,
    })
}
