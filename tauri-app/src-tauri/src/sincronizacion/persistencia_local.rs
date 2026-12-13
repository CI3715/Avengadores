//! Persistencia local en SQLite para mapeo de cuentas, cuotas pendientes y cola offline.
//!
//! Requerimientos cubiertos:
//! - INV-18: Persistencia local de asociación grupo -> cuenta personal activa en su moneda.
//!   Esta información vive exclusivamente en el cliente y nunca se envía al servidor (INV-16, RES-02).
//! - RF-COM-10: Almacenamiento local de partes pendientes de aplicar cuando un grupo no tiene cuenta configurada.
//! - RNF-17 / ESC-09: Cola local persistida de gastos de grupo registrados sin conexión con Idempotency-Key.

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

/// Inicializa las tablas auxiliares en el SQLite local del cliente.
///
/// Crea las tablas `grupo_cuentas`, `partes_pendientes` y `cola_gastos_offline`
/// si no existen previamente.
pub fn inicializar_tablas_locales(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS grupo_cuentas (
            grupo_id TEXT PRIMARY KEY,
            cuenta_id TEXT NOT NULL DEFAULT '',
            categoria_id TEXT NOT NULL DEFAULT 'cat-otros'
        );

        CREATE TABLE IF NOT EXISTS partes_pendientes (
            id TEXT PRIMARY KEY,
            grupo_id TEXT NOT NULL,
            evento_json TEXT NOT NULL,
            recibido_en TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS cola_gastos_offline (
            id TEXT PRIMARY KEY,
            idempotency_key TEXT UNIQUE NOT NULL,
            grupo_id TEXT NOT NULL,
            payload_json TEXT NOT NULL,
            estado TEXT NOT NULL CHECK(estado IN ('PENDIENTE', 'FALLIDO')),
            error_mensaje TEXT,
            creado_en TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS sincronizacion_metadatos (
            clave TEXT PRIMARY KEY,
            valor TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS grupos_cache_local (
            id TEXT PRIMARY KEY,
            payload_json TEXT NOT NULL,
            actualizado_en TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS sync_lotes_procesados (
            destino_id TEXT NOT NULL DEFAULT '',
            lote_id TEXT NOT NULL,
            dispositivo_id TEXT NOT NULL,
            procesado_en TEXT NOT NULL,
            PRIMARY KEY(destino_id, lote_id)
        );

        CREATE TABLE IF NOT EXISTS sync_eventos_publicados (
            destino_id TEXT NOT NULL DEFAULT '',
            evento_id TEXT NOT NULL,
            lote_id TEXT NOT NULL,
            publicado_en TEXT NOT NULL,
            PRIMARY KEY(destino_id, evento_id)
        );

        CREATE TABLE IF NOT EXISTS sync_configuracion (
            clave TEXT PRIMARY KEY,
            valor TEXT NOT NULL
        );",
    )?;

    // Migración de esquema en caso de existir tablas previas sin la columna destino_id:
    let migrar_lotes = conn
        .prepare("PRAGMA table_info(sync_lotes_procesados)")
        .and_then(|mut stmt| {
            let mut rows = stmt.query([])?;
            let mut tiene_col = false;
            while let Some(row) = rows.next()? {
                let name: String = row.get(1)?;
                if name == "destino_id" {
                    tiene_col = true;
                    break;
                }
            }
            Ok(!tiene_col)
        })
        .unwrap_or(false);

    if migrar_lotes {
        let _ = conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS sync_lotes_procesados_nueva (
                destino_id TEXT NOT NULL DEFAULT '',
                lote_id TEXT NOT NULL,
                dispositivo_id TEXT NOT NULL,
                procesado_en TEXT NOT NULL,
                PRIMARY KEY(destino_id, lote_id)
            );
            INSERT OR IGNORE INTO sync_lotes_procesados_nueva (destino_id, lote_id, dispositivo_id, procesado_en)
                SELECT '', lote_id, dispositivo_id, procesado_en FROM sync_lotes_procesados;
            DROP TABLE sync_lotes_procesados;
            ALTER TABLE sync_lotes_procesados_nueva RENAME TO sync_lotes_procesados;",
        );
    }

    let migrar_eventos = conn
        .prepare("PRAGMA table_info(sync_eventos_publicados)")
        .and_then(|mut stmt| {
            let mut rows = stmt.query([])?;
            let mut tiene_col = false;
            while let Some(row) = rows.next()? {
                let name: String = row.get(1)?;
                if name == "destino_id" {
                    tiene_col = true;
                    break;
                }
            }
            Ok(!tiene_col)
        })
        .unwrap_or(false);

    if migrar_eventos {
        let _ = conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS sync_eventos_publicados_nueva (
                destino_id TEXT NOT NULL DEFAULT '',
                evento_id TEXT NOT NULL,
                lote_id TEXT NOT NULL,
                publicado_en TEXT NOT NULL,
                PRIMARY KEY(destino_id, evento_id)
            );
            INSERT OR IGNORE INTO sync_eventos_publicados_nueva (destino_id, evento_id, lote_id, publicado_en)
                SELECT '', evento_id, lote_id, publicado_en FROM sync_eventos_publicados;
            DROP TABLE sync_eventos_publicados;
            ALTER TABLE sync_eventos_publicados_nueva RENAME TO sync_eventos_publicados;",
        );
    }

    // Migración Entrega 9: añadir columna categoria_id en grupo_cuentas con default 'cat-otros'
    let migrar_grupo_categoria = conn
        .prepare("PRAGMA table_info(grupo_cuentas)")
        .and_then(|mut stmt| {
            let mut rows = stmt.query([])?;
            let mut tiene_col = false;
            while let Some(row) = rows.next()? {
                let name: String = row.get(1)?;
                if name == "categoria_id" {
                    tiene_col = true;
                    break;
                }
            }
            Ok(!tiene_col)
        })
        .unwrap_or(false);

    if migrar_grupo_categoria {
        let _ = conn.execute_batch(
            "ALTER TABLE grupo_cuentas ADD COLUMN categoria_id TEXT NOT NULL DEFAULT 'cat-otros';",
        );
    }

    Ok(())
}

// =========================================================================
// 1. Mapeo Grupo -> Cuenta Personal (INV-18, INV-16)
// =========================================================================

/// Asocia un grupo a una cuenta personal donde se aplicarán sus cuotas.
///
/// Si el grupo ya tenía una cuenta asignada, se actualiza a la nueva.
pub fn asociar_grupo_cuenta(
    conn: &Connection,
    grupo_id: &str,
    cuenta_id: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO grupo_cuentas (grupo_id, cuenta_id, categoria_id)
         VALUES (?1, ?2, 'cat-otros')
         ON CONFLICT(grupo_id) DO UPDATE SET cuenta_id = excluded.cuenta_id",
        params![grupo_id, cuenta_id],
    )?;
    Ok(())
}

/// Obtiene el identificador de la cuenta personal asignada a un grupo.
pub fn obtener_cuenta_grupo(
    conn: &Connection,
    grupo_id: &str,
) -> Result<Option<String>, rusqlite::Error> {
    let opt: Option<String> = conn
        .query_row(
            "SELECT cuenta_id FROM grupo_cuentas WHERE grupo_id = ?1",
            params![grupo_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(opt.filter(|c| !c.trim().is_empty()))
}

/// Elimina la asociación de un grupo con su cuenta personal.
pub fn desasociar_grupo_cuenta(conn: &Connection, grupo_id: &str) -> Result<(), rusqlite::Error> {
    conn.execute(
        "DELETE FROM grupo_cuentas WHERE grupo_id = ?1",
        params![grupo_id],
    )?;
    Ok(())
}

/// Devuelve todas las asociaciones grupo -> cuenta guardadas en el dispositivo.
pub fn listar_asociaciones_grupo(
    conn: &Connection,
) -> Result<Vec<(String, String)>, rusqlite::Error> {
    let mut stmt =
        conn.prepare("SELECT grupo_id, cuenta_id FROM grupo_cuentas WHERE cuenta_id != ''")?;
    let filas = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    let mut resultado = Vec::new();
    for fila in filas {
        resultado.push(fila?);
    }
    Ok(resultado)
}

/// Guarda la categoría por defecto para las cuotas entrantes de un grupo (RF-LIB-07, INV-16).
/// Si `categoria_id` viene vacío, aplica `'cat-otros'`. Preserva la `cuenta_id` ya configurada.
pub fn configurar_categoria_grupo(
    conn: &Connection,
    grupo_id: &str,
    categoria_id: &str,
) -> Result<String, rusqlite::Error> {
    let cat_limpia = {
        let t = categoria_id.trim();
        if t.is_empty() {
            dominio::CATEGORIA_GRUPO_POR_DEFECTO.to_string()
        } else {
            t.to_string()
        }
    };
    conn.execute(
        "INSERT INTO grupo_cuentas (grupo_id, cuenta_id, categoria_id)
         VALUES (?1, '', ?2)
         ON CONFLICT(grupo_id) DO UPDATE SET categoria_id = excluded.categoria_id",
        params![grupo_id, cat_limpia],
    )?;
    Ok(cat_limpia)
}

/// Obtiene la categoría configurada para las cuotas entrantes de un grupo (default `'cat-otros'`).
pub fn obtener_categoria_grupo(
    conn: &Connection,
    grupo_id: &str,
) -> Result<String, rusqlite::Error> {
    let opt: Option<String> = conn
        .query_row(
            "SELECT categoria_id FROM grupo_cuentas WHERE grupo_id = ?1",
            params![grupo_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(opt
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| dominio::CATEGORIA_GRUPO_POR_DEFECTO.to_string()))
}

// =========================================================================
// 2. Bandeja de Partes Pendientes de Aplicar (RF-COM-10)
// =========================================================================

/// Representación en BD de una cuota de grupo retenida en espera de asignación de cuenta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartePendiente {
    pub id: String,
    pub grupo_id: String,
    pub evento_json: String,
    pub recibido_en: String,
}

/// Guarda una cuota recibida en la bandeja de pendientes de aplicar.
pub fn guardar_parte_pendiente(
    conn: &Connection,
    id: &str,
    grupo_id: &str,
    evento_json: &str,
) -> Result<(), rusqlite::Error> {
    let ahora = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO partes_pendientes (id, grupo_id, evento_json, recibido_en)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO NOTHING",
        params![id, grupo_id, evento_json, ahora],
    )?;
    Ok(())
}

/// Lista todas las partes pendientes de aplicar retenidas en el dispositivo.
pub fn listar_partes_pendientes(conn: &Connection) -> Result<Vec<PartePendiente>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, grupo_id, evento_json, recibido_en
         FROM partes_pendientes
         ORDER BY recibido_en ASC",
    )?;
    let filas = stmt.query_map([], |row| {
        Ok(PartePendiente {
            id: row.get(0)?,
            grupo_id: row.get(1)?,
            evento_json: row.get(2)?,
            recibido_en: row.get(3)?,
        })
    })?;
    let mut lista = Vec::new();
    for fila in filas {
        lista.push(fila?);
    }
    Ok(lista)
}

/// Lista las partes pendientes de un grupo específico.
pub fn listar_partes_pendientes_por_grupo(
    conn: &Connection,
    grupo_id: &str,
) -> Result<Vec<PartePendiente>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, grupo_id, evento_json, recibido_en
         FROM partes_pendientes
         WHERE grupo_id = ?1
         ORDER BY recibido_en ASC",
    )?;
    let filas = stmt.query_map(params![grupo_id], |row| {
        Ok(PartePendiente {
            id: row.get(0)?,
            grupo_id: row.get(1)?,
            evento_json: row.get(2)?,
            recibido_en: row.get(3)?,
        })
    })?;
    let mut lista = Vec::new();
    for fila in filas {
        lista.push(fila?);
    }
    Ok(lista)
}

/// Elimina una cuota de la bandeja de pendientes tras haber sido aplicada exitosamente.
pub fn eliminar_parte_pendiente(conn: &Connection, id: &str) -> Result<(), rusqlite::Error> {
    conn.execute("DELETE FROM partes_pendientes WHERE id = ?1", params![id])?;
    Ok(())
}

/// Cuenta cuántas partes pendientes existen en total.
pub fn contar_partes_pendientes(conn: &Connection) -> Result<usize, rusqlite::Error> {
    let total: i64 = conn.query_row("SELECT COUNT(*) FROM partes_pendientes", [], |row| {
        row.get(0)
    })?;
    Ok(total as usize)
}

/// Cuenta cuántas partes pendientes existen para un grupo específico.
pub fn contar_partes_pendientes_grupo(
    conn: &Connection,
    grupo_id: &str,
) -> Result<usize, rusqlite::Error> {
    let total: i64 = conn.query_row(
        "SELECT COUNT(*) FROM partes_pendientes WHERE grupo_id = ?1",
        params![grupo_id],
        |row| row.get(0),
    )?;
    Ok(total as usize)
}

// =========================================================================
// 3. Cola de Gastos Offline con Idempotencia (RNF-17, ESC-09)
// =========================================================================

/// Elemento encolado en la cola local de salida para gastos offline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GastoOfflineItem {
    pub id: String,
    pub idempotency_key: String,
    pub grupo_id: String,
    pub payload_json: String,
    pub estado: String,
    pub error_mensaje: Option<String>,
    pub creado_en: String,
}

/// Encola un nuevo gasto de grupo registrado sin conexión con su Idempotency-Key.
pub fn encolar_gasto_offline(
    conn: &Connection,
    id: &str,
    idempotency_key: &str,
    grupo_id: &str,
    payload_json: &str,
) -> Result<(), rusqlite::Error> {
    let ahora = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO cola_gastos_offline (
            id, idempotency_key, grupo_id, payload_json, estado, error_mensaje, creado_en
        ) VALUES (?1, ?2, ?3, ?4, 'PENDIENTE', NULL, ?5)",
        params![id, idempotency_key, grupo_id, payload_json, ahora],
    )?;
    Ok(())
}

/// Lista todas las operaciones en cola pendientes de envío ordenadas por antigüedad (FIFO).
pub fn listar_gastos_offline_pendientes(
    conn: &Connection,
) -> Result<Vec<GastoOfflineItem>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, idempotency_key, grupo_id, payload_json, estado, error_mensaje, creado_en
         FROM cola_gastos_offline
         WHERE estado = 'PENDIENTE'
         ORDER BY creado_en ASC",
    )?;
    let filas = stmt.query_map([], |row| {
        Ok(GastoOfflineItem {
            id: row.get(0)?,
            idempotency_key: row.get(1)?,
            grupo_id: row.get(2)?,
            payload_json: row.get(3)?,
            estado: row.get(4)?,
            error_mensaje: row.get(5)?,
            creado_en: row.get(6)?,
        })
    })?;
    let mut lista = Vec::new();
    for fila in filas {
        lista.push(fila?);
    }
    Ok(lista)
}

/// Elimina una operación de la cola tras confirmación o descarte.
pub fn eliminar_gasto_offline(conn: &Connection, id: &str) -> Result<(), rusqlite::Error> {
    conn.execute("DELETE FROM cola_gastos_offline WHERE id = ?1", params![id])?;
    Ok(())
}

/// Marca una operación de la cola como fallida por error del servidor con su detalle.
pub fn marcar_gasto_offline_fallido(
    conn: &Connection,
    id: &str,
    error: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "UPDATE cola_gastos_offline SET estado = 'FALLIDO', error_mensaje = ?1 WHERE id = ?2",
        params![error, id],
    )?;
    Ok(())
}

/// Cuenta cuántas operaciones pendientes quedan en la cola de salida.
pub fn contar_gastos_offline_pendientes(conn: &Connection) -> Result<usize, rusqlite::Error> {
    let total: i64 = conn.query_row(
        "SELECT COUNT(*) FROM cola_gastos_offline WHERE estado = 'PENDIENTE'",
        [],
        |row| row.get(0),
    )?;
    Ok(total as usize)
}

// Aliases para compatibilidad con módulos de sincronización y Tauri
pub use asociar_grupo_cuenta as asociar_cuenta_a_grupo;
pub use eliminar_gasto_offline as eliminar_de_cola;
pub use listar_gastos_offline_pendientes as listar_cola_offline;
pub use obtener_cuenta_grupo as obtener_cuenta_de_grupo;
pub type PartePendienteLocal = PartePendiente;
pub type ElementoColaOffline = GastoOfflineItem;

pub fn guardar_en_cola_offline(
    conn: &Connection,
    idempotency_key: &str,
    grupo_id: &str,
    payload_json: &str,
) -> Result<(), rusqlite::Error> {
    let id = uuid::Uuid::new_v4().to_string();
    encolar_gasto_offline(conn, &id, idempotency_key, grupo_id, payload_json)
}

// =========================================================================
// 4. Metadatos de Sincronización y Métricas (Entrega 7)
// =========================================================================

pub fn guardar_ultima_sincronizacion(
    conn: &Connection,
    timestamp_iso: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO sincronizacion_metadatos (clave, valor)
         VALUES ('ultima_sincronizacion', ?1)
         ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
        params![timestamp_iso],
    )?;
    Ok(())
}

pub fn obtener_ultima_sincronizacion(conn: &Connection) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT valor FROM sincronizacion_metadatos WHERE clave = 'ultima_sincronizacion'",
        [],
        |row| row.get(0),
    )
    .optional()
}

pub fn guardar_usuario_activo(conn: &Connection, usuario_id: &str) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO sincronizacion_metadatos (clave, valor)
         VALUES ('usuario_activo_id', ?1)
         ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
        params![usuario_id],
    )?;
    Ok(())
}

pub fn obtener_usuario_activo(conn: &Connection) -> Option<String> {
    conn.query_row(
        "SELECT valor FROM sincronizacion_metadatos WHERE clave = 'usuario_activo_id'",
        [],
        |row| row.get(0),
    )
    .ok()
}

pub fn limpiar_usuario_activo(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute(
        "DELETE FROM sincronizacion_metadatos WHERE clave = 'usuario_activo_id'",
        [],
    )?;
    Ok(())
}

pub fn reiniciar_cursor_local(conn: &Connection, usuario_id: &str) -> Result<(), rusqlite::Error> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS sync_cursores (
            usuario_id TEXT PRIMARY KEY,
            cursor INTEGER NOT NULL CHECK (cursor >= 0)
        );",
        [],
    )?;
    conn.execute(
        "INSERT INTO sync_cursores (usuario_id, cursor) VALUES (?1, 0)
         ON CONFLICT(usuario_id) DO UPDATE SET cursor = 0",
        params![usuario_id],
    )?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstadoSincronizacionDto {
    pub ultima_sincronizacion: Option<String>,
    pub cursor: i64,
    pub movimientos_aplicados: usize,
    pub partes_pendientes: usize,
    pub gastos_en_cola: usize,
    pub gastos_rechazados: usize,
}

pub fn obtener_estado_sincronizacion(
    conn: &Connection,
    usuario_id: &str,
) -> Result<EstadoSincronizacionDto, rusqlite::Error> {
    let ultima_sincronizacion = obtener_ultima_sincronizacion(conn)?;

    let cursor: i64 = conn
        .query_row(
            "SELECT cursor FROM sync_cursores WHERE usuario_id = ?1",
            params![usuario_id],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let movimientos_aplicados: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM eventos_libro WHERE tipo = 'GastoDeGrupoAplicado'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let partes_pendientes: i64 = conn
        .query_row("SELECT COUNT(*) FROM partes_pendientes", [], |row| {
            row.get(0)
        })
        .unwrap_or(0);

    let gastos_en_cola: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM cola_gastos_offline WHERE estado = 'PENDIENTE'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let gastos_rechazados: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM cola_gastos_offline WHERE estado = 'FALLIDO'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    Ok(EstadoSincronizacionDto {
        ultima_sincronizacion,
        cursor,
        movimientos_aplicados: movimientos_aplicados as usize,
        partes_pendientes: partes_pendientes as usize,
        gastos_en_cola: gastos_en_cola as usize,
        gastos_rechazados: gastos_rechazados as usize,
    })
}

// =========================================================================
// 5. Copia local de grupos para uso sin conexión (Punto 13)
// =========================================================================

pub fn guardar_copia_grupo(
    conn: &Connection,
    grupo_id: &str,
    payload_json: &str,
    actualizado_en: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO grupos_cache_local (id, payload_json, actualizado_en)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(id) DO UPDATE SET
            payload_json = excluded.payload_json,
            actualizado_en = excluded.actualizado_en",
        params![grupo_id, payload_json, actualizado_en],
    )?;
    Ok(())
}

pub fn obtener_copia_grupo(
    conn: &Connection,
    grupo_id: &str,
) -> Result<Option<(String, String)>, rusqlite::Error> {
    conn.query_row(
        "SELECT payload_json, actualizado_en FROM grupos_cache_local WHERE id = ?1",
        params![grupo_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

pub fn eliminar_copia_grupo(conn: &Connection, grupo_id: &str) -> Result<(), rusqlite::Error> {
    conn.execute(
        "DELETE FROM grupos_cache_local WHERE id = ?1",
        params![grupo_id],
    )?;
    Ok(())
}

pub fn guardar_copia_listado_grupos(
    conn: &Connection,
    payload_json: &str,
    actualizado_en: &str,
) -> Result<(), rusqlite::Error> {
    guardar_copia_grupo(conn, "__listado_grupos__", payload_json, actualizado_en)
}

pub fn obtener_copia_listado_grupos(
    conn: &Connection,
) -> Result<Option<(String, String)>, rusqlite::Error> {
    obtener_copia_grupo(conn, "__listado_grupos__")
}

// =========================================================================
// 6. DTOs de Cola Offline y Partes Pendientes
// =========================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GastoColaOfflineDto {
    pub id: String,
    pub grupo_id: String,
    pub nombre_grupo: String,
    pub concepto: String,
    pub fecha: String,
    pub moneda: String,
    pub monto_formateado: String,
    pub estado: String,
    pub error_mensaje: Option<String>,
}

pub fn listar_cola_offline_dtos(
    conn: &Connection,
) -> Result<Vec<GastoColaOfflineDto>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, grupo_id, payload_json, estado, error_mensaje
         FROM cola_gastos_offline
         ORDER BY creado_en ASC",
    )?;
    let filas = stmt.query_map([], |row| {
        let id: String = row.get(0)?;
        let grupo_id: String = row.get(1)?;
        let payload_json: String = row.get(2)?;
        let estado: String = row.get(3)?;
        let error_mensaje: Option<String> = row.get(4)?;

        let val: serde_json::Value = serde_json::from_str(&payload_json).unwrap_or_default();
        let nombre_grupo = val["nombre_grupo"]
            .as_str()
            .unwrap_or("Grupo sin nombre")
            .to_string();
        let concepto = val["concepto"].as_str().unwrap_or("Gasto").to_string();
        let fecha = val["fecha"].as_str().unwrap_or("").to_string();
        let moneda = val["moneda"]
            .as_str()
            .unwrap_or("Moneda desconocida")
            .to_string();

        let monto_formateado = formatear_monto_pendiente(&val);

        Ok(GastoColaOfflineDto {
            id,
            grupo_id,
            nombre_grupo,
            concepto,
            fecha,
            moneda,
            monto_formateado,
            estado,
            error_mensaje,
        })
    })?;

    let mut lista = Vec::new();
    for f in filas {
        lista.push(f?);
    }
    Ok(lista)
}

pub fn descartar_gasto_fallido(conn: &Connection, id: &str) -> Result<(), (String, String)> {
    let estado_opt: Option<String> = conn
        .query_row(
            "SELECT estado FROM cola_gastos_offline WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| ("sistema".into(), format!("Error en base de datos: {}", e)))?;

    match estado_opt {
        Some(estado) if estado == "FALLIDO" => {
            conn.execute("DELETE FROM cola_gastos_offline WHERE id = ?1", params![id])
                .map_err(|e| {
                    (
                        "sistema".into(),
                        format!("Error al eliminar de cola: {}", e),
                    )
                })?;
            Ok(())
        }
        Some(_) => Err((
            "id".into(),
            "Solo se pueden descartar gastos en estado FALLIDO".into(),
        )),
        None => Err((
            "id".into(),
            "No se encontró el gasto en la cola offline".into(),
        )),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PartePendienteDto {
    pub id: String,
    pub grupo_id: String,
    pub nombre_grupo: String,
    pub concepto: String,
    pub fecha: String,
    pub moneda: String,
    pub monto_formateado: String,
    pub incluye_redondeo: bool,
}

pub fn listar_partes_pendientes_dtos(
    conn: &Connection,
) -> Result<Vec<PartePendienteDto>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, grupo_id, evento_json FROM partes_pendientes ORDER BY recibido_en ASC",
    )?;
    let filas = stmt.query_map([], |row| {
        let id: String = row.get(0)?;
        let grupo_id: String = row.get(1)?;
        let evento_json: String = row.get(2)?;

        let val: serde_json::Value = serde_json::from_str(&evento_json).unwrap_or_default();
        let nombre_grupo = val["nombre_grupo"]
            .as_str()
            .unwrap_or("Grupo sin nombre")
            .to_string();
        let concepto = val["concepto"].as_str().unwrap_or("Gasto").to_string();
        let fecha = val["fecha"].as_str().unwrap_or("").to_string();
        let moneda = val["moneda"]
            .as_str()
            .unwrap_or("Moneda desconocida")
            .to_string();

        let monto_formateado = formatear_monto_pendiente(&val);
        let incluye_redondeo = val["incluye_redondeo"].as_bool().unwrap_or(false);

        Ok(PartePendienteDto {
            id,
            grupo_id,
            nombre_grupo,
            concepto,
            fecha,
            moneda,
            monto_formateado,
            incluye_redondeo,
        })
    })?;

    let mut resultado = Vec::new();
    for f in filas {
        resultado.push(f?);
    }
    Ok(resultado)
}

// =========================================================================
// 5. Metadatos de Sincronización Multi-Dispositivo (Entrega 8: RNF-10, RF-INT-04)
// =========================================================================

/// Obtiene o crea de forma persistente el UUID de instalación del dispositivo.
pub fn obtener_o_crear_dispositivo_id(conn: &Connection) -> Result<String, rusqlite::Error> {
    let clave = "dispositivo_instalacion_id";
    if let Some(id) = obtener_sync_config(conn, clave)? {
        let trimmed = id.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    let nuevo_id = uuid::Uuid::new_v4().to_string();
    guardar_sync_config(conn, clave, &nuevo_id)?;
    Ok(nuevo_id)
}

pub fn obtener_lotes_procesados(
    conn: &Connection,
    destino_id: &str,
) -> Result<std::collections::HashSet<String>, rusqlite::Error> {
    let mut stmt =
        conn.prepare("SELECT lote_id FROM sync_lotes_procesados WHERE destino_id = ?1")?;
    let rows = stmt.query_map(params![destino_id], |row| row.get(0))?;
    let mut lotes = std::collections::HashSet::new();
    for r in rows {
        lotes.insert(r?);
    }
    Ok(lotes)
}

pub fn registrar_lote_procesado(
    conn: &Connection,
    destino_id: &str,
    lote_id: &str,
    dispositivo_id: &str,
) -> Result<(), rusqlite::Error> {
    let ahora = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO sync_lotes_procesados (destino_id, lote_id, dispositivo_id, procesado_en)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(destino_id, lote_id) DO NOTHING",
        params![destino_id, lote_id, dispositivo_id, ahora],
    )?;
    Ok(())
}

pub fn obtener_eventos_publicados(
    conn: &Connection,
    destino_id: &str,
) -> Result<std::collections::HashSet<String>, rusqlite::Error> {
    let mut stmt =
        conn.prepare("SELECT evento_id FROM sync_eventos_publicados WHERE destino_id = ?1")?;
    let rows = stmt.query_map(params![destino_id], |row| row.get(0))?;
    let mut eventos = std::collections::HashSet::new();
    for r in rows {
        eventos.insert(r?);
    }
    Ok(eventos)
}

pub fn registrar_eventos_publicados(
    conn: &Connection,
    destino_id: &str,
    evento_ids: &[String],
    lote_id: &str,
) -> Result<(), rusqlite::Error> {
    let ahora = Utc::now().to_rfc3339();
    for id in evento_ids {
        conn.execute(
            "INSERT INTO sync_eventos_publicados (destino_id, evento_id, lote_id, publicado_en)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(destino_id, evento_id) DO NOTHING",
            params![destino_id, id, lote_id, ahora],
        )?;
    }
    Ok(())
}

pub fn guardar_ultima_sincronizacion_destino(
    conn: &Connection,
    destino_id: &str,
    timestamp_iso: &str,
) -> Result<(), rusqlite::Error> {
    let clave = format!("ultima_sync_{}", destino_id);
    guardar_sync_config(conn, &clave, timestamp_iso)
}

pub fn obtener_ultima_sincronizacion_destino(
    conn: &Connection,
    destino_id: &str,
) -> Result<Option<String>, rusqlite::Error> {
    let clave = format!("ultima_sync_{}", destino_id);
    obtener_sync_config(conn, &clave)
}

pub fn obtener_sync_config(
    conn: &Connection,
    clave: &str,
) -> Result<Option<String>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT valor FROM sync_configuracion WHERE clave = ?1")?;
    let mut rows = stmt.query(params![clave])?;
    if let Some(row) = rows.next()? {
        Ok(Some(row.get(0)?))
    } else {
        Ok(None)
    }
}

pub fn guardar_sync_config(
    conn: &Connection,
    clave: &str,
    valor: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO sync_configuracion (clave, valor)
         VALUES (?1, ?2)
         ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
        params![clave, valor],
    )?;
    Ok(())
}

pub fn obtener_siguiente_secuencia_lote(conn: &Connection) -> Result<u64, rusqlite::Error> {
    let clave = "secuencia_lote_local";
    let actual_str = obtener_sync_config(conn, clave)?.unwrap_or_else(|| "0".to_string());
    let actual: u64 = actual_str.parse().unwrap_or(0);
    let siguiente = actual + 1;
    guardar_sync_config(conn, clave, &siguiente.to_string())?;
    Ok(siguiente)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conn_memoria() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        inicializar_tablas_locales(&conn).unwrap();
        conn
    }

    #[test]
    fn test_asociacion_grupo_cuenta_persistencia_y_actualizacion() {
        let conn = conn_memoria();

        // 1. Inicialmente no hay cuenta asociada
        assert_eq!(obtener_cuenta_grupo(&conn, "grupo_1").unwrap(), None);

        // 2. Asociar grupo_1 -> cuenta_a
        asociar_grupo_cuenta(&conn, "grupo_1", "cuenta_a").unwrap();
        assert_eq!(
            obtener_cuenta_grupo(&conn, "grupo_1").unwrap(),
            Some("cuenta_a".to_string())
        );

        // 3. Reasignar grupo_1 -> cuenta_b (INV-18: la elección puede cambiarse)
        asociar_grupo_cuenta(&conn, "grupo_1", "cuenta_b").unwrap();
        assert_eq!(
            obtener_cuenta_grupo(&conn, "grupo_1").unwrap(),
            Some("cuenta_b".to_string())
        );

        // 4. Desasociar grupo_1
        desasociar_grupo_cuenta(&conn, "grupo_1").unwrap();
        assert_eq!(obtener_cuenta_grupo(&conn, "grupo_1").unwrap(), None);
    }

    #[test]
    fn test_partes_pendientes_ciclo_completo() {
        let conn = conn_memoria();

        // 1. Guardar 2 partes pendientes para grupo_1 y 1 para grupo_2
        guardar_parte_pendiente(&conn, "p1", "grupo_1", r#"{"monto":"10.00"}"#).unwrap();
        guardar_parte_pendiente(&conn, "p2", "grupo_1", r#"{"monto":"20.00"}"#).unwrap();
        guardar_parte_pendiente(&conn, "p3", "grupo_2", r#"{"monto":"30.00"}"#).unwrap();

        assert_eq!(contar_partes_pendientes(&conn).unwrap(), 3);
        assert_eq!(contar_partes_pendientes_grupo(&conn, "grupo_1").unwrap(), 2);
        assert_eq!(contar_partes_pendientes_grupo(&conn, "grupo_2").unwrap(), 1);

        // 2. Listar por grupo
        let pendientes_g1 = listar_partes_pendientes_por_grupo(&conn, "grupo_1").unwrap();
        assert_eq!(pendientes_g1.len(), 2);
        assert_eq!(pendientes_g1[0].id, "p1");
        assert_eq!(pendientes_g1[1].id, "p2");

        // 3. Eliminar p1 tras aplicarse
        eliminar_parte_pendiente(&conn, "p1").unwrap();
        assert_eq!(contar_partes_pendientes_grupo(&conn, "grupo_1").unwrap(), 1);
    }

    #[test]
    fn test_cola_offline_fifo_y_idempotencia() {
        let conn = conn_memoria();

        // 1. Encolar dos operaciones con idempotency keys distintas
        encolar_gasto_offline(
            &conn,
            "op_1",
            "idem_uuid_1",
            "grupo_viaje",
            r#"{"concepto":"Hotel"}"#,
        )
        .unwrap();
        encolar_gasto_offline(
            &conn,
            "op_2",
            "idem_uuid_2",
            "grupo_viaje",
            r#"{"concepto":"Cena"}"#,
        )
        .unwrap();

        assert_eq!(contar_gastos_offline_pendientes(&conn).unwrap(), 2);

        // 2. La clave de idempotencia debe ser UNIQUE en BD
        let duplicada = encolar_gasto_offline(
            &conn,
            "op_3",
            "idem_uuid_1",
            "grupo_viaje",
            r#"{"concepto":"Hotel intento 2"}"#,
        );
        assert!(duplicada.is_err());

        // 3. Listar en orden FIFO
        let cola = listar_gastos_offline_pendientes(&conn).unwrap();
        assert_eq!(cola.len(), 2);
        assert_eq!(cola[0].id, "op_1");
        assert_eq!(cola[1].id, "op_2");

        // 4. Eliminar op_1 (despacho exitoso)
        eliminar_gasto_offline(&conn, "op_1").unwrap();
        assert_eq!(contar_gastos_offline_pendientes(&conn).unwrap(), 1);

        // 5. Marcar op_2 como fallida
        marcar_gasto_offline_fallido(&conn, "op_2", "Regla de porcentajes inválida").unwrap();
        assert_eq!(contar_gastos_offline_pendientes(&conn).unwrap(), 0);
    }

    #[test]
    fn test_metadatos_sincronizacion_y_estado_metricas() {
        let conn = conn_memoria();

        assert_eq!(obtener_ultima_sincronizacion(&conn).unwrap(), None);
        guardar_ultima_sincronizacion(&conn, "2026-11-23T00:00:00Z").unwrap();
        assert_eq!(
            obtener_ultima_sincronizacion(&conn).unwrap(),
            Some("2026-11-23T00:00:00Z".to_string())
        );

        let estado = obtener_estado_sincronizacion(&conn, "usuario_1").unwrap();
        assert_eq!(estado.cursor, 0);
        assert_eq!(estado.gastos_en_cola, 0);
        assert_eq!(estado.gastos_rechazados, 0);
        assert_eq!(estado.partes_pendientes, 0);
    }

    #[test]
    fn test_copia_local_grupos_ciclo() {
        let conn = conn_memoria();

        guardar_copia_grupo(&conn, "g1", r#"{"nombre":"Viaje"}"#, "2026-11-23T01:00:00Z").unwrap();
        let (payload, fecha) = obtener_copia_grupo(&conn, "g1").unwrap().unwrap();
        assert_eq!(payload, r#"{"nombre":"Viaje"}"#);
        assert_eq!(fecha, "2026-11-23T01:00:00Z");

        eliminar_copia_grupo(&conn, "g1").unwrap();
        assert_eq!(obtener_copia_grupo(&conn, "g1").unwrap(), None);
    }

    #[test]
    fn test_descartar_gasto_fallido_reglas() {
        let conn = conn_memoria();

        encolar_gasto_offline(
            &conn,
            "op_p",
            "k_p",
            "g1",
            r#"{"nombre_grupo":"Viaje","concepto":"Hotel","monto":"50.00","moneda":"USD","fecha":"2026-11-23"}"#,
        )
        .unwrap();

        // Intento de descartar pendiente debe fallar
        let err_pendiente = descartar_gasto_fallido(&conn, "op_p");
        assert!(err_pendiente.is_err());
        assert_eq!(err_pendiente.unwrap_err().0, "id");

        // Marcar fallido y descartar
        marcar_gasto_offline_fallido(&conn, "op_p", "Error 400").unwrap();
        let dtos = listar_cola_offline_dtos(&conn).unwrap();
        assert_eq!(dtos.len(), 1);
        assert_eq!(dtos[0].estado, "FALLIDO");
        assert_eq!(dtos[0].monto_formateado, "50,00");
        assert_eq!(dtos[0].nombre_grupo, "Viaje");

        assert!(descartar_gasto_fallido(&conn, "op_p").is_ok());
        assert_eq!(listar_cola_offline_dtos(&conn).unwrap().len(), 0);
    }

    #[test]
    fn test_dispositivo_id_persistencia_y_estabilidad() {
        let conn = conn_memoria();

        // 1. Primer acceso genera un UUID válido
        let id_1 = obtener_o_crear_dispositivo_id(&conn).unwrap();
        assert!(!id_1.trim().is_empty());
        assert!(uuid::Uuid::parse_str(&id_1).is_ok());

        // 2. Siguientes accesos deben devolver el mismo ID exactamente
        let id_2 = obtener_o_crear_dispositivo_id(&conn).unwrap();
        assert_eq!(id_1, id_2);

        // 3. Otra base de datos produce un ID distinto
        let conn_otra = conn_memoria();
        let id_otra = obtener_o_crear_dispositivo_id(&conn_otra).unwrap();
        assert_ne!(id_1, id_otra);
    }

    #[test]
    fn test_lotes_y_eventos_particionados_por_destino() {
        let conn = conn_memoria();
        let destino_a = "carpeta:/ruta/a";
        let destino_b = "git:https://remoto.git/repo:main";

        // Registrar lotes en destino A
        registrar_lote_procesado(&conn, destino_a, "lote_001", "disp_1").unwrap();
        registrar_lote_procesado(&conn, destino_a, "lote_002", "disp_2").unwrap();

        // Registrar eventos en destino A
        registrar_eventos_publicados(
            &conn,
            destino_a,
            &["ev_1".to_string(), "ev_2".to_string()],
            "lote_001",
        )
        .unwrap();

        // En destino A deben estar presentes
        let lotes_a = obtener_lotes_procesados(&conn, destino_a).unwrap();
        assert_eq!(lotes_a.len(), 2);
        assert!(lotes_a.contains("lote_001"));
        assert!(lotes_a.contains("lote_002"));

        let evs_a = obtener_eventos_publicados(&conn, destino_a).unwrap();
        assert_eq!(evs_a.len(), 2);
        assert!(evs_a.contains("ev_1"));
        assert!(evs_a.contains("ev_2"));

        // En destino B deben estar vacíos (aislamiento estricto por destino)
        let lotes_b = obtener_lotes_procesados(&conn, destino_b).unwrap();
        assert!(lotes_b.is_empty());
        let evs_b = obtener_eventos_publicados(&conn, destino_b).unwrap();
        assert!(evs_b.is_empty());

        // Timestamps de última sincronización por destino
        guardar_ultima_sincronizacion_destino(&conn, destino_a, "2026-11-26T10:00:00Z").unwrap();
        assert_eq!(
            obtener_ultima_sincronizacion_destino(&conn, destino_a).unwrap(),
            Some("2026-11-26T10:00:00Z".to_string())
        );
        assert_eq!(
            obtener_ultima_sincronizacion_destino(&conn, destino_b).unwrap(),
            None
        );
    }

    #[test]
    fn test_categoria_por_grupo_default_independencia_y_migracion() {
        let conn = conn_memoria();

        // 1. Por defecto devuelve 'cat-otros' aunque el grupo no exista en la tabla
        assert_eq!(
            obtener_categoria_grupo(&conn, "grupo_casa").unwrap(),
            "cat-otros"
        );

        // 2. Configurar categoría antes de elegir cuenta no crea cuenta fantasma
        let guardada = configurar_categoria_grupo(&conn, "grupo_casa", "cat-serv").unwrap();
        assert_eq!(guardada, "cat-serv");
        assert_eq!(
            obtener_categoria_grupo(&conn, "grupo_casa").unwrap(),
            "cat-serv"
        );
        assert_eq!(obtener_cuenta_grupo(&conn, "grupo_casa").unwrap(), None);
        assert!(listar_asociaciones_grupo(&conn).unwrap().is_empty());

        // 3. Asociar cuenta después preserva la categoría ya configurada
        asociar_grupo_cuenta(&conn, "grupo_casa", "cta_usd_1").unwrap();
        assert_eq!(
            obtener_cuenta_grupo(&conn, "grupo_casa").unwrap(),
            Some("cta_usd_1".to_string())
        );
        assert_eq!(
            obtener_categoria_grupo(&conn, "grupo_casa").unwrap(),
            "cat-serv"
        );

        // 4. Cambiar categoría después preserva la cuenta ya configurada
        configurar_categoria_grupo(&conn, "grupo_casa", "cat-alim").unwrap();
        assert_eq!(
            obtener_cuenta_grupo(&conn, "grupo_casa").unwrap(),
            Some("cta_usd_1".to_string())
        );
        assert_eq!(
            obtener_categoria_grupo(&conn, "grupo_casa").unwrap(),
            "cat-alim"
        );

        // 5. Simular tabla heredada de Entrega 7 sin columna categoria_id y verificar migración
        let conn_legacy = Connection::open_in_memory().unwrap();
        conn_legacy
            .execute_batch(
                "CREATE TABLE grupo_cuentas (
                    grupo_id TEXT PRIMARY KEY,
                    cuenta_id TEXT NOT NULL
                );
                INSERT INTO grupo_cuentas (grupo_id, cuenta_id) VALUES ('g_legacy', 'cta_1');",
            )
            .unwrap();
        inicializar_tablas_locales(&conn_legacy).unwrap();
        assert_eq!(
            obtener_categoria_grupo(&conn_legacy, "g_legacy").unwrap(),
            "cat-otros"
        );
        assert_eq!(
            obtener_cuenta_grupo(&conn_legacy, "g_legacy").unwrap(),
            Some("cta_1".to_string())
        );
    }
}

fn formatear_monto_pendiente(valor: &serde_json::Value) -> String {
    let texto = match &valor["monto"] {
        serde_json::Value::String(texto) => texto.clone(),
        serde_json::Value::Number(numero) => numero.to_string(),
        _ => return "Monto inválido".to_string(),
    };

    let monto = match texto.parse::<rust_decimal::Decimal>() {
        Ok(monto) => monto,
        Err(_) => return "Monto inválido".to_string(),
    };

    let decimales = match valor.get("decimales") {
        Some(precision) => match precision.as_u64() {
            Some(precision) if (2..=8).contains(&precision) => precision as u32,
            _ => return "Precisión inválida".to_string(),
        },
        // Los registros antiguos no guardaban la precisión.
        // Conservamos sus decimales significativos, con un mínimo de dos.
        None => monto.normalize().scale().max(2),
    };

    if decimales > 8 || monto.normalize().scale() > decimales {
        return "Precisión inválida".to_string();
    }

    crate::vista_grupos::formatear_monto_con_precision(monto, decimales)
}

#[cfg(test)]
mod formato_pendientes_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn conserva_ocho_decimales_y_separadores_de_miles() {
        assert_eq!(
            formatear_monto_pendiente(&json!({
                "monto": "1234.00000001",
                "decimales": 8
            })),
            "1.234,00000001"
        );
        assert_eq!(
            formatear_monto_pendiente(&json!({
                "monto": "0.00000001",
                "decimales": 8
            })),
            "0,00000001"
        );
    }

    #[test]
    fn admite_registros_antiguos_sin_precision() {
        assert_eq!(
            formatear_monto_pendiente(&json!({"monto": "1234.50"})),
            "1.234,50"
        );
        assert_eq!(
            formatear_monto_pendiente(&json!({"monto": "0.00000001"})),
            "0,00000001"
        );
        assert_eq!(formatear_monto_pendiente(&json!({"monto": 10})), "10,00");
    }

    #[test]
    fn no_convierte_datos_invalidos_en_cero() {
        assert_eq!(
            formatear_monto_pendiente(&json!({"monto": "incorrecto"})),
            "Monto inválido"
        );
        assert_eq!(formatear_monto_pendiente(&json!({})), "Monto inválido");
        assert_eq!(
            formatear_monto_pendiente(&json!({
                "monto": "0.00000001",
                "decimales": 2
            })),
            "Precisión inválida"
        );
    }
}
