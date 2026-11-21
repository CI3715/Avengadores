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
            cuenta_id TEXT NOT NULL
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
        );",
    )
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
        "INSERT INTO grupo_cuentas (grupo_id, cuenta_id)
         VALUES (?1, ?2)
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
    conn.query_row(
        "SELECT cuenta_id FROM grupo_cuentas WHERE grupo_id = ?1",
        params![grupo_id],
        |row| row.get(0),
    )
    .optional()
}

/// Elimina la asociación de un grupo con su cuenta personal.
pub fn desasociar_grupo_cuenta(
    conn: &Connection,
    grupo_id: &str,
) -> Result<(), rusqlite::Error> {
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
    let mut stmt = conn.prepare("SELECT grupo_id, cuenta_id FROM grupo_cuentas")?;
    let filas = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    let mut resultado = Vec::new();
    for fila in filas {
        resultado.push(fila?);
    }
    Ok(resultado)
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
pub fn listar_partes_pendientes(
    conn: &Connection,
) -> Result<Vec<PartePendiente>, rusqlite::Error> {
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
pub fn eliminar_parte_pendiente(
    conn: &Connection,
    id: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "DELETE FROM partes_pendientes WHERE id = ?1",
        params![id],
    )?;
    Ok(())
}

/// Cuenta cuántas partes pendientes existen en total.
pub fn contar_partes_pendientes(
    conn: &Connection,
) -> Result<usize, rusqlite::Error> {
    let total: i64 = conn.query_row(
        "SELECT COUNT(*) FROM partes_pendientes",
        [],
        |row| row.get(0),
    )?;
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
pub fn eliminar_gasto_offline(
    conn: &Connection,
    id: &str,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "DELETE FROM cola_gastos_offline WHERE id = ?1",
        params![id],
    )?;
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
pub fn contar_gastos_offline_pendientes(
    conn: &Connection,
) -> Result<usize, rusqlite::Error> {
    let total: i64 = conn.query_row(
        "SELECT COUNT(*) FROM cola_gastos_offline WHERE estado = 'PENDIENTE'",
        [],
        |row| row.get(0),
    )?;
    Ok(total as usize)
}

// Aliases para compatibilidad con módulos de sincronización y Tauri
pub use asociar_grupo_cuenta as asociar_cuenta_a_grupo;
pub use obtener_cuenta_grupo as obtener_cuenta_de_grupo;
pub use listar_gastos_offline_pendientes as listar_cola_offline;
pub use eliminar_gasto_offline as eliminar_de_cola;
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
}
