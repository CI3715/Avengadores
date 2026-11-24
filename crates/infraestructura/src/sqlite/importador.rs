use std::collections::HashMap;

use aplicacion::{
    dtos::{ColisionImportacionDto, ResumenImportacionDto},
    errores::ErrorAplicacion,
    puertos::RepositorioImportacion,
};
use dominio::{fusionar_evento, EventoLibro, ResultadoFusion};
use rusqlite::params;
use uuid::Uuid;

use super::RepositorioSqlite;

fn error_importacion(error: impl std::fmt::Display) -> ErrorAplicacion {
    ErrorAplicacion::Repositorio(format!("Error en importación SQLite: {error}"))
}

impl RepositorioImportacion for RepositorioSqlite {
    fn aplicar_importacion_transaccional(
        &mut self,
        eventos_candidatos: &[EventoLibro],
    ) -> Result<ResumenImportacionDto, ErrorAplicacion> {
        let mut conn = self.conexion_mutex().lock().map_err(error_importacion)?;
        let tx = conn.transaction().map_err(error_importacion)?;

        let mut existentes: HashMap<Uuid, EventoLibro> = HashMap::new();
        {
            let mut stmt = tx
                .prepare("SELECT payload FROM eventos_libro;")
                .map_err(error_importacion)?;
            let rows = stmt
                .query_map([], |row| row.get::<_, String>(0))
                .map_err(error_importacion)?;

            for row in rows {
                let payload = row.map_err(error_importacion)?;
                let evento: EventoLibro = serde_json::from_str(&payload).map_err(|e| {
                    ErrorAplicacion::Repositorio(format!(
                        "Corrupción detectada en payload JSON del libro: {}",
                        e
                    ))
                })?;
                existentes.insert(evento.id(), evento);
            }
        }

        let mut nuevos = 0usize;
        let mut repetidos = 0usize;
        let mut rechazados = Vec::new();

        for candidato in eventos_candidatos {
            match fusionar_evento(&existentes, candidato.clone()) {
                ResultadoFusion::Aceptado => {
                    let id_str = candidato.id().to_string();
                    let tipo_str = candidato.tipo_str();
                    let timestamp_str = candidato.timestamp().to_rfc3339();
                    let dispositivo = candidato.dispositivo_origen();
                    let payload_json = serde_json::to_string(candidato).map_err(|e| {
                        ErrorAplicacion::Repositorio(format!(
                            "Error serializando payload del evento {}: {}",
                            id_str, e
                        ))
                    })?;

                    tx.execute(
                        "INSERT INTO eventos_libro (id, tipo, timestamp, dispositivo_origen, payload)
                         VALUES (?1, ?2, ?3, ?4, ?5);",
                        params![id_str, tipo_str, timestamp_str, dispositivo, payload_json],
                    )
                    .map_err(error_importacion)?;

                    existentes.insert(candidato.id(), candidato.clone());
                    nuevos += 1;
                }
                ResultadoFusion::YaExistente => {
                    repetidos += 1;
                }
                ResultadoFusion::RechazadoColision { id, motivo } => {
                    rechazados.push(ColisionImportacionDto {
                        id: id.to_string(),
                        motivo,
                    });
                }
            }
        }

        tx.commit().map_err(error_importacion)?;

        let mensaje_resumen = if rechazados.is_empty() {
            format!("{} nuevos, {} ya existían", nuevos, repetidos)
        } else {
            format!(
                "{} nuevos, {} ya existían, {} rechazados por colisión",
                nuevos,
                repetidos,
                rechazados.len()
            )
        };

        Ok(ResumenImportacionDto {
            nuevos,
            repetidos,
            rechazados,
            mensaje_resumen,
        })
    }
}
