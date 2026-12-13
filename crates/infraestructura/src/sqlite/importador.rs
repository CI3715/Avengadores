use std::collections::{HashMap, HashSet};

use aplicacion::{
    dtos::{ColisionImportacionDto, ResumenImportacionDto},
    errores::ErrorAplicacion,
    puertos::RepositorioImportacion,
};
use dominio::{fusionar_evento, EventoLibro, ResultadoFusion};
use rusqlite::{params, OptionalExtension, TransactionBehavior};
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
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error_importacion)?;

        let mut existentes: HashMap<Uuid, EventoLibro> = HashMap::new();
        {
            let mut stmt = tx
                .prepare("SELECT payload FROM eventos_libro WHERE id = ?1;")
                .map_err(error_importacion)?;
            let mut ids_consultados = HashSet::new();

            for candidato in eventos_candidatos {
                let id = candidato.id();
                if !ids_consultados.insert(id) {
                    continue;
                }
                let id_str = id.to_string();
                let payload_opt: Option<String> = stmt
                    .query_row(params![id_str], |row| row.get(0))
                    .optional()
                    .map_err(error_importacion)?;
                if let Some(payload) = payload_opt {
                    let evento: EventoLibro = serde_json::from_str(&payload).map_err(|e| {
                        ErrorAplicacion::Repositorio(format!(
                            "Corrupción detectada en payload JSON del libro: {}",
                            e
                        ))
                    })?;
                    existentes.insert(evento.id(), evento);
                }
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

#[cfg(test)]
mod tests {
    use super::*;
    use aplicacion::puertos::RepositorioLibro;
    use chrono::{NaiveDate, TimeZone, Utc};
    use dominio::{CodigoMoneda, CuentaCreada, TasaRegistrada, TipoCuenta};
    use rust_decimal::Decimal;

    #[test]
    fn atomicidad_rollback_sql_en_medio_de_transaccion() {
        let mut repo = RepositorioSqlite::abrir_en_memoria().expect("abrir SQLite en memoria");
        let ts_base = Utc.with_ymd_and_hms(2026, 11, 24, 12, 0, 0).unwrap();

        let ev_cuenta = EventoLibro::CuentaCreada(CuentaCreada {
            id: Uuid::from_u128(1001),
            cuenta_id: Uuid::from_u128(2001),
            nombre: "Principal".into(),
            tipo: TipoCuenta::Efectivo,
            moneda: CodigoMoneda::USD,
            saldo_inicial: Decimal::new(10000, 2),
            fecha_contable: Some(NaiveDate::from_ymd_opt(2026, 11, 24).unwrap()),
            timestamp: ts_base,
            dispositivo_origen: "pc-test".into(),
        });
        repo.guardar_evento(&ev_cuenta).unwrap();

        let ev_antes_fallo = EventoLibro::TasaRegistrada(TasaRegistrada {
            id: Uuid::from_u128(1004),
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: Decimal::new(4500, 2),
            fecha: NaiveDate::from_ymd_opt(2026, 11, 24).unwrap(),
            fuente: "BCV".into(),
            timestamp: ts_base + chrono::Duration::seconds(3),
            dispositivo_origen: "pc-remoto".into(),
        });
        let ev_dispara_fallo = EventoLibro::TasaRegistrada(TasaRegistrada {
            id: Uuid::from_u128(1005),
            moneda_origen: "USDT".into(),
            moneda_destino: "VES".into(),
            valor: Decimal::new(4600, 2),
            fecha: NaiveDate::from_ymd_opt(2026, 11, 24).unwrap(),
            fuente: "P2P".into(),
            timestamp: ts_base + chrono::Duration::seconds(4),
            dispositivo_origen: "pc-remoto".into(),
        });

        {
            let conn = repo.conexion_mutex().lock().unwrap();
            let sql_trigger = format!(
                "CREATE TEMP TRIGGER fallo_acid_test
                 BEFORE INSERT ON eventos_libro
                 WHEN NEW.id = '{}'
                 BEGIN
                     SELECT RAISE(ABORT, 'Fallo inducido a mitad de transacción');
                 END;",
                ev_dispara_fallo.id()
            );
            conn.execute_batch(&sql_trigger)
                .expect("crear trigger temporal");
        }

        let err_tx = repo
            .aplicar_importacion_transaccional(&[ev_antes_fallo.clone(), ev_dispara_fallo])
            .expect_err("la transacción debe fallar en el segundo evento");
        assert!(matches!(err_tx, ErrorAplicacion::Repositorio(_)));

        let eventos_post_rollback = repo.listar_eventos().unwrap();
        assert_eq!(eventos_post_rollback.len(), 1);
        assert!(!eventos_post_rollback
            .iter()
            .any(|e| e.id() == ev_antes_fallo.id()));
    }
}
