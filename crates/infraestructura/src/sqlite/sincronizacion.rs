use std::collections::HashSet;

use aplicacion::{errores::ErrorAplicacion, puertos::RepositorioSincronizacion};
use dominio::{EventoLibro, GastoDeGrupoAplicado};
use rusqlite::{params, OptionalExtension, TransactionBehavior};

use super::RepositorioSqlite;

fn error_sqlite(error: impl std::fmt::Display) -> ErrorAplicacion {
    ErrorAplicacion::Repositorio(format!("Error de sincronización SQLite: {error}"))
}

impl RepositorioSincronizacion for RepositorioSqlite {
    fn obtener_cursor(&self, usuario_id: &str) -> Result<i64, ErrorAplicacion> {
        let usuario_id = usuario_id.trim();
        if usuario_id.is_empty() {
            return Err(error_sqlite("El usuario de sincronización es obligatorio"));
        }

        let conn = self.conn.lock().map_err(error_sqlite)?;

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
        let usuario_id = usuario_id.trim();
        if usuario_id.is_empty() {
            return Err(error_sqlite("El usuario de sincronización es obligatorio"));
        }

        let conn = self.conn.lock().map_err(error_sqlite)?;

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
        let usuario_id = usuario_id.trim();
        if usuario_id.is_empty() {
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
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error_sqlite)?;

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

            let payload_existente: Option<String> = tx
                .query_row(
                    "SELECT payload FROM eventos_libro WHERE id = ?1",
                    params![&id_local],
                    |row| row.get(0),
                )
                .optional()
                .map_err(error_sqlite)?;

            if let Some(json_existente) = payload_existente {
                let existente: EventoLibro =
                    serde_json::from_str(&json_existente).map_err(error_sqlite)?;
                if existente != evento {
                    return Err(error_sqlite(format!(
                        "Colisión de identidad para cuota {}: ya existe en eventos_libro con contenido distinto",
                        id_local
                    )));
                }
                tx.execute(
                    "INSERT OR IGNORE INTO sync_aplicados
                        (usuario_id, evento_servidor_id, evento_local_id)
                     VALUES (?1, ?2, ?3)",
                    params![usuario_id, id_servidor, id_local],
                )
                .map_err(error_sqlite)?;
                continue;
            }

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
