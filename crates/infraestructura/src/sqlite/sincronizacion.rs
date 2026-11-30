use std::collections::HashSet;

use aplicacion::{errores::ErrorAplicacion, puertos::RepositorioSincronizacion};
use dominio::{EventoLibro, GastoDeGrupoAplicado};
use rusqlite::{params, Connection, OptionalExtension};

use super::RepositorioSqlite;

fn error_sqlite(error: impl std::fmt::Display) -> ErrorAplicacion {
    ErrorAplicacion::Repositorio(format!("Error de sincronización SQLite: {error}"))
}

fn preparar_tablas(conn: &Connection) -> Result<(), ErrorAplicacion> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS sync_cursores (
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

        CREATE TRIGGER IF NOT EXISTS gasto_grupo_inmutable_update
        BEFORE UPDATE ON eventos_libro
        WHEN OLD.tipo = 'GastoDeGrupoAplicado'
        BEGIN
            SELECT RAISE(ABORT, 'Un gasto de grupo aplicado es inmutable');
        END;

        CREATE TRIGGER IF NOT EXISTS gasto_grupo_inmutable_delete
        BEFORE DELETE ON eventos_libro
        WHEN OLD.tipo = 'GastoDeGrupoAplicado'
        BEGIN
            SELECT RAISE(ABORT, 'Un gasto de grupo aplicado es inmutable');
        END;",
    )
    .map_err(error_sqlite)
}

impl RepositorioSincronizacion for RepositorioSqlite {
    fn obtener_cursor(&self, usuario_id: &str) -> Result<i64, ErrorAplicacion> {
        if usuario_id.trim().is_empty() {
            return Err(error_sqlite("El usuario de sincronización es obligatorio"));
        }

        let conn = self.conn.lock().map_err(error_sqlite)?;
        preparar_tablas(&conn)?;

        let cursor = conn
            .query_row(
                "SELECT cursor FROM sync_cursores WHERE usuario_id = ?1",
                params![usuario_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(error_sqlite)?;

        Ok(cursor.unwrap_or(0))
    }

    fn eventos_servidor_aplicados(
        &self,
        usuario_id: &str,
    ) -> Result<HashSet<String>, ErrorAplicacion> {
        if usuario_id.trim().is_empty() {
            return Err(error_sqlite("El usuario de sincronización es obligatorio"));
        }

        let conn = self.conn.lock().map_err(error_sqlite)?;
        preparar_tablas(&conn)?;

        let mut consulta = conn
            .prepare("SELECT evento_servidor_id FROM sync_aplicados WHERE usuario_id = ?1")
            .map_err(error_sqlite)?;

        let filas = consulta
            .query_map(params![usuario_id], |row| row.get::<_, String>(0))
            .map_err(error_sqlite)?;

        filas
            .collect::<Result<HashSet<_>, _>>()
            .map_err(error_sqlite)
    }

    fn guardar_lote_con_cursor(
        &mut self,
        usuario_id: &str,
        cursor_esperado: i64,
        cursor_nuevo: i64,
        cuotas: &[GastoDeGrupoAplicado],
    ) -> Result<usize, ErrorAplicacion> {
        if usuario_id.trim().is_empty() {
            return Err(error_sqlite("El usuario de sincronización es obligatorio"));
        }

        if cursor_esperado < 0 || cursor_nuevo < 0 {
            return Err(error_sqlite("El cursor no puede ser negativo"));
        }

        // Un lote vacío permite reiniciar el cursor para reprocesar el historial.
        if !cuotas.is_empty() && cursor_nuevo < cursor_esperado {
            return Err(error_sqlite("El cursor de un lote no puede retroceder"));
        }

        let mut conn = self.conn.lock().map_err(error_sqlite)?;
        preparar_tablas(&conn)?;
        let tx = conn.transaction().map_err(error_sqlite)?;

        let actual: i64 = tx
            .query_row(
                "SELECT cursor FROM sync_cursores WHERE usuario_id = ?1",
                params![usuario_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(error_sqlite)?
            .unwrap_or(0);

        if actual != cursor_esperado {
            return Err(error_sqlite(
                "El cursor cambió durante la sincronización. Vuelve a consultar los cambios",
            ));
        }

        let mut insertados = 0;

        for cuota in cuotas {
            let id_servidor = cuota.evento_servidor_id.trim();
            if id_servidor.is_empty() {
                return Err(error_sqlite("El identificador del evento es obligatorio"));
            }

            let existe: bool = tx
                .query_row(
                    "SELECT EXISTS(
                    SELECT 1 FROM sync_aplicados
                    WHERE usuario_id = ?1 AND evento_servidor_id = ?2
                )",
                    params![usuario_id, id_servidor],
                    |row| row.get(0),
                )
                .map_err(error_sqlite)?;

            if existe {
                continue;
            }

            let mut normalizada = cuota.clone();
            normalizada.evento_servidor_id = id_servidor.to_string();
            let evento = EventoLibro::GastoDeGrupoAplicado(normalizada);
            let payload = serde_json::to_string(&evento).map_err(error_sqlite)?;
            let id_local = evento.id().to_string();

            tx.execute(
                "INSERT INTO eventos_libro
                    (id, tipo, timestamp, dispositivo_origen, payload)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    id_local,
                    evento.tipo_str(),
                    evento.timestamp().to_rfc3339(),
                    evento.dispositivo_origen(),
                    payload,
                ],
            )
            .map_err(error_sqlite)?;

            tx.execute(
                "INSERT INTO sync_aplicados
                    (usuario_id, evento_servidor_id, evento_local_id)
                 VALUES (?1, ?2, ?3)",
                params![usuario_id, id_servidor, id_local],
            )
            .map_err(error_sqlite)?;

            insertados += 1;
        }

        tx.execute(
            "INSERT INTO sync_cursores (usuario_id, cursor)
             VALUES (?1, ?2)
             ON CONFLICT(usuario_id) DO UPDATE SET cursor = excluded.cursor",
            params![usuario_id, cursor_nuevo],
        )
        .map_err(error_sqlite)?;

        tx.commit().map_err(error_sqlite)?;
        Ok(insertados)
    }
}
