use aplicacion::casos_de_uso::{AplicarCuotaDeGrupoDto, AplicarCuotaDeGrupoUseCase};
use aplicacion::dtos::ErrorValidacionDto;
use aplicacion::proyectar_categorias;
use aplicacion::puertos::{RepositorioLibro, RepositorioSincronizacion};
use dominio::{TipoCategoria, CATEGORIA_GRUPO_POR_DEFECTO};
use infraestructura::{GeneradorIdUuid, RelojSistema, RepositorioSqlite};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

use super::persistencia_local;
use crate::cola_offline::despachador::vaciar_cola_offline;
use crate::servicios_remotos::{CambioEventoRemoto, ClienteServidor};

fn err_gral(m: impl ToString) -> ErrorValidacionDto {
    ErrorValidacionDto {
        campo: "general".to_string(),
        mensaje: m.to_string(),
    }
}

/// Resuelve la categoría vigente configurada para las cuotas de un grupo.
/// Si no hay categoría configurada o si la categoría fue archivada/eliminada posteriormente,
/// usa por defecto `'cat-otros'` para no interrumpir la recepción de cuotas (RF-LIB-07).
fn resolver_categoria_grupo_vigente(
    repo: &RepositorioSqlite,
    grupo_id: &str,
) -> Result<String, String> {
    let configurada = {
        let conn = repo.conexion_mutex().lock().map_err(|e| e.to_string())?;
        persistencia_local::obtener_categoria_grupo(&conn, grupo_id).map_err(|e| e.to_string())?
    };

    if configurada == CATEGORIA_GRUPO_POR_DEFECTO {
        return Ok(configurada);
    }

    let eventos = repo.listar_eventos().map_err(|e| e.to_string())?;
    let proyectadas = proyectar_categorias(&eventos);
    let es_valida = proyectadas
        .iter()
        .any(|c| c.id == configurada && !c.archivada && c.tipo == TipoCategoria::Gasto);

    if es_valida {
        Ok(configurada)
    } else {
        Ok(CATEGORIA_GRUPO_POR_DEFECTO.to_string())
    }
}

/// funcion generada con la IA pi
/// Formatea un mensaje amigable para la interfaz de usuario según la cantidad de cuotas pendientes (ADR-17).
pub fn formatear_aviso_pendientes(cantidad: usize, grupo: &str) -> String {
    match cantidad {
        0 => String::new(),
        1 => format!("Tienes 1 gasto pendiente de aplicar en {}", grupo),
        n => format!("Tienes {} gastos pendientes de aplicar en {}", n, grupo),
    }
}

/// Resultado de la operación de sincronización completa en segundo plano.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SincronizacionResultadoDto {
    pub gastos_despachados_offline: usize,
    pub descartados: usize,
    pub eventos_procesados: usize,
    pub movimientos_nuevos: usize,
    pub duplicados_ignorados: usize,
    pub partes_pendientes: usize,
    pub nuevo_cursor: i64,
    pub ultima_sincronizacion: String,
}

/// Ejecuta el ciclo completo de sincronización bidireccional (ESC-05, ESC-09, RF-COM-10, INV-18):
/// 1. Vacía la cola local de gastos offline enviándolos con su Idempotency-Key.
/// 2. Consulta al servidor los eventos de cambios posteriores al cursor actual.
/// 3. Aplica de forma idempotente las cuotas en las cuentas elegidas, o las retiene si no tienen cuenta.
pub async fn sincronizar_todo(
    repo_mutex: &Mutex<RepositorioSqlite>,
    cliente: &ClienteServidor,
    token: &str,
    reloj: &RelojSistema,
    generador_id: &GeneradorIdUuid,
    dispositivo: &str,
    usuario_id: &str,
) -> Result<SincronizacionResultadoDto, ErrorValidacionDto> {
    // Fase 1: Vaciado de cola offline (ESC-09)
    let despachados = vaciar_cola_offline(repo_mutex, cliente, token)
        .await
        .map_err(|e| err_gral(format!("Fallo al vaciar cola offline: {}", e)))?;

    // Fase 2: Descarga y aplicación de cambios remotos (RF-COM-10, INV-13, INV-15)
    let mut cursor_actual = {
        let repo = repo_mutex.lock().map_err(err_gral)?;
        repo.obtener_cursor(usuario_id).unwrap_or(0)
    };
    let mut total_eventos = 0;
    let mut movimientos_nuevos = 0;
    let mut duplicados_ignorados = 0;

    loop {
        let resp = cliente.obtener_cambios(token, cursor_actual).await?;

        if resp.eventos.is_empty() {
            break;
        }

        {
            let mut repo = repo_mutex.lock().map_err(err_gral)?;
            for ev in &resp.eventos {
                let cuenta_opt = {
                    let conn = repo.conexion_mutex().lock().map_err(err_gral)?;
                    persistencia_local::obtener_cuenta_de_grupo(&conn, &ev.grupo_id).map_err(
                        |e| err_gral(format!("Error en persistencia local de grupo: {}", e)),
                    )?
                };

                let fecha_parsed = chrono::NaiveDate::parse_from_str(&ev.fecha, "%Y-%m-%d");

                if let (Some(cuenta_id_str), Ok(fecha)) = (cuenta_opt, fecha_parsed) {
                    if let Ok(cuenta_uuid) = uuid::Uuid::parse_str(&cuenta_id_str) {
                        let nombre_grupo = if ev.nombre_grupo.trim().is_empty() {
                            "Grupo".to_string()
                        } else {
                            ev.nombre_grupo.clone()
                        };

                        let categoria_grupo = resolver_categoria_grupo_vigente(&repo, &ev.grupo_id)
                            .map_err(|e| {
                                err_gral(format!("Error al resolver categoría del grupo: {}", e))
                            })?;

                        let cuota_dto = AplicarCuotaDeGrupoDto {
                            evento_servidor_id: ev.id.clone(),
                            usuario_id: usuario_id.to_string(),
                            grupo_id: ev.grupo_id.clone(),
                            gasto_id: ev.gasto_id.clone(),
                            nombre_grupo,
                            concepto: ev.concepto.clone(),
                            cuenta_id: cuenta_uuid,
                            moneda: ev.moneda.clone(),
                            monto: ev.monto,
                            fecha,
                            incluye_redondeo: ev.incluye_redondeo,
                            categoria_id: Some(categoria_grupo),
                        };

                        let mut caso_uso = AplicarCuotaDeGrupoUseCase::nuevo(
                            &mut *repo,
                            reloj,
                            generador_id,
                            dispositivo,
                        );
                        let reporte_cuota = caso_uso
                            .ejecutar_con_metricas(
                                usuario_id,
                                cursor_actual,
                                ev.posicion,
                                &[cuota_dto],
                            )
                            .map_err(|e| {
                                err_gral(format!("Error al aplicar cuota al libro: {}", e))
                            })?;

                        movimientos_nuevos += reporte_cuota.aplicados;
                        duplicados_ignorados += reporte_cuota.duplicados_ignorados;
                    } else {
                        let conn = repo.conexion_mutex().lock().map_err(err_gral)?;
                        persistencia_local::guardar_parte_pendiente(
                            &conn,
                            &ev.id,
                            &ev.grupo_id,
                            &serde_json::to_string(ev).unwrap_or_default(),
                        )
                        .map_err(|e| {
                            err_gral(format!("Error al guardar parte pendiente: {}", e))
                        })?;
                    }
                } else {
                    let conn = repo.conexion_mutex().lock().map_err(err_gral)?;
                    persistencia_local::guardar_parte_pendiente(
                        &conn,
                        &ev.id,
                        &ev.grupo_id,
                        &serde_json::to_string(ev).unwrap_or_default(),
                    )
                    .map_err(|e| err_gral(format!("Error al guardar parte pendiente: {}", e)))?;
                }
                total_eventos += 1;
            }

            repo.guardar_lote_con_cursor(usuario_id, cursor_actual, resp.nuevo_cursor, &[])
                .map_err(|e| {
                    err_gral(format!("Error al avanzar cursor de sincronización: {}", e))
                })?;
        }

        cursor_actual = resp.nuevo_cursor;

        if !resp.quedan_mas {
            break;
        }
    }

    let ahora_iso = chrono::Utc::now().to_rfc3339();

    // Guardar timestamp de última sincronización exitosa
    {
        let repo = repo_mutex.lock().map_err(err_gral)?;
        let conn = repo.conexion_mutex().lock().map_err(err_gral)?;
        persistencia_local::guardar_ultima_sincronizacion(&conn, &ahora_iso).map_err(|e| {
            err_gral(format!(
                "Error al registrar timestamp de sincronización: {}",
                e
            ))
        })?;
    }

    let pendientes = {
        let repo = repo_mutex.lock().map_err(err_gral)?;
        let conn = repo.conexion_mutex().lock().map_err(err_gral)?;
        persistencia_local::listar_partes_pendientes(&conn)
            .map(|v| v.len())
            .unwrap_or(0)
    };

    Ok(SincronizacionResultadoDto {
        gastos_despachados_offline: despachados.exitosos,
        descartados: despachados.descartados,
        eventos_procesados: total_eventos,
        movimientos_nuevos,
        duplicados_ignorados,
        partes_pendientes: pendientes,
        nuevo_cursor: cursor_actual,
        ultima_sincronizacion: ahora_iso,
    })
}

/// Aplica reactivamente todas las partes pendientes acumuladas para un grupo
/// cuando el usuario le asigna por primera vez una cuenta personal (RF-COM-10).
pub fn despachar_partes_pendientes_grupo(
    repo: &mut RepositorioSqlite,
    reloj: &RelojSistema,
    generador_id: &GeneradorIdUuid,
    dispositivo: &str,
    usuario_id: &str,
    grupo_id: &str,
    cuenta_id: &str,
) -> Result<usize, String> {
    let cuenta_uuid = uuid::Uuid::parse_str(cuenta_id)
        .map_err(|e| format!("Identificador de cuenta inválido: {}", e))?;

    let pendientes = {
        let conn = repo.conexion_mutex().lock().map_err(|e| e.to_string())?;
        persistencia_local::listar_partes_pendientes(&conn)
            .map_err(|e| format!("Error al listar pendientes: {}", e))?
    };

    let categoria_grupo = resolver_categoria_grupo_vigente(repo, grupo_id)?;

    let mut aplicadas = 0;
    for p in pendientes {
        if p.grupo_id == grupo_id {
            if let Ok(ev) = serde_json::from_str::<CambioEventoRemoto>(&p.evento_json) {
                if let Ok(fecha) = chrono::NaiveDate::parse_from_str(&ev.fecha, "%Y-%m-%d") {
                    let nombre_grupo = if ev.nombre_grupo.trim().is_empty() {
                        "Grupo".to_string()
                    } else {
                        ev.nombre_grupo.clone()
                    };

                    let cuota_dto = AplicarCuotaDeGrupoDto {
                        evento_servidor_id: ev.id.clone(),
                        usuario_id: usuario_id.to_string(),
                        grupo_id: ev.grupo_id.clone(),
                        gasto_id: ev.gasto_id.clone(),
                        nombre_grupo,
                        concepto: ev.concepto.clone(),
                        cuenta_id: cuenta_uuid,
                        moneda: ev.moneda.clone(),
                        monto: ev.monto,
                        fecha,
                        incluye_redondeo: ev.incluye_redondeo,
                        categoria_id: Some(categoria_grupo.clone()),
                    };

                    let cursor = repo.obtener_cursor(usuario_id).unwrap_or(0);
                    let mut caso_uso =
                        AplicarCuotaDeGrupoUseCase::nuevo(repo, reloj, generador_id, dispositivo);

                    if caso_uso
                        .ejecutar(usuario_id, cursor, cursor, &[cuota_dto])
                        .is_ok()
                    {
                        let conn = repo.conexion_mutex().lock().map_err(|e| e.to_string())?;
                        let _ = persistencia_local::eliminar_parte_pendiente(&conn, &p.id);
                        aplicadas += 1;
                    }
                }
            }
        }
    }

    Ok(aplicadas)
}

// =========================================================================
// Sincronización Multi-Dispositivo Descentralizada (Entrega 8: RF-INT-03..07, RNF-10)
// =========================================================================

use aplicacion::puertos::TransporteSincronizacion;
use dominio::fusion::{fusionar_evento, ResultadoFusion};
use dominio::EventoLibro;
use std::collections::HashMap;

/// Informe detallado del resultado de sincronización multi-dispositivo (RF-INT-04, RNF-10).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InformeSyncDto {
    pub enviados: usize,
    pub recibidos: usize,
    pub rechazados: usize,
    pub fecha: String,
    pub motivo_rechazos: Vec<String>,
}

fn cargar_mapa_eventos(
    conn: &rusqlite::Connection,
) -> Result<HashMap<uuid::Uuid, EventoLibro>, String> {
    let mut stmt = conn
        .prepare("SELECT payload FROM eventos_libro")
        .map_err(|e| format!("Error al preparar consulta de eventos: {}", e))?;
    let rows = stmt
        .query_map([], |row| {
            let payload: String = row.get(0)?;
            Ok(payload)
        })
        .map_err(|e| format!("Error en query_map de eventos: {}", e))?;

    let mut mapa = HashMap::new();
    for r in rows {
        let payload = r.map_err(|e| e.to_string())?;
        if let Ok(evento) = serde_json::from_str::<EventoLibro>(&payload) {
            mapa.insert(evento.id(), evento);
        }
    }
    Ok(mapa)
}

fn insertar_evento_directo(
    conn: &rusqlite::Connection,
    evento: &EventoLibro,
) -> Result<(), String> {
    let id_str = evento.id().to_string();
    let tipo_str = evento.tipo_str();
    let timestamp_str = evento.timestamp().to_rfc3339();
    let dispositivo = evento.dispositivo_origen();
    let payload_json = serde_json::to_string(evento).map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO eventos_libro (id, tipo, timestamp, dispositivo_origen, payload)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO NOTHING;",
        rusqlite::params![id_str, tipo_str, timestamp_str, dispositivo, payload_json],
    )
    .map_err(|e| format!("Error al insertar evento en SQLite: {}", e))?;

    Ok(())
}

fn obtener_eventos_pendientes_subida(
    conn: &rusqlite::Connection,
    publicados: &std::collections::HashSet<String>,
) -> Result<Vec<(String, EventoLibro)>, String> {
    let mut stmt = conn
        .prepare("SELECT id, payload FROM eventos_libro ORDER BY timestamp ASC")
        .map_err(|e| format!("Error al consultar eventos locales: {}", e))?;

    let rows = stmt
        .query_map([], |row| {
            let id: String = row.get(0)?;
            let payload: String = row.get(1)?;
            Ok((id, payload))
        })
        .map_err(|e| format!("Error al iterar eventos: {}", e))?;

    let mut pendientes = Vec::new();
    for r in rows {
        let (id, payload) = r.map_err(|e| e.to_string())?;
        if !publicados.contains(&id) {
            if let Ok(ev) = serde_json::from_str::<EventoLibro>(&payload) {
                pendientes.push((id, ev));
            }
        }
    }
    Ok(pendientes)
}

/// Orquestador para sincronización física multi-dispositivo descentralizada (RNF-10, RF-INT-03..07).
/// Ejecuta el ciclo incremental en 4 pasos: Traer -> Fusionar -> Enviar -> Publicar.
pub struct OrquestadorSincronizacion<T: TransporteSincronizacion> {
    pub transporte: T,
    pub dispositivo_id: String,
    pub frase_paso: Option<String>,
}

impl<T: TransporteSincronizacion> OrquestadorSincronizacion<T> {
    pub fn nuevo(
        transporte: T,
        dispositivo_id: impl Into<String>,
        frase_paso: Option<String>,
    ) -> Self {
        Self {
            transporte,
            dispositivo_id: dispositivo_id.into(),
            frase_paso,
        }
    }

    pub fn sincronizar_ahora(&self, conn: &rusqlite::Connection) -> Result<InformeSyncDto, String> {
        // Asegurar esquema local y tablas particionadas por destino
        persistencia_local::inicializar_tablas_locales(conn).map_err(|e| e.to_string())?;

        let destino_id = self.transporte.destino_id();

        // Exigir frase de paso en el llavero: los lotes de sincronización física se cifran siempre
        let pass = self
            .frase_paso
            .as_ref()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                "Se requiere frase de paso para la sincronización multi-dispositivo".to_string()
            })?;

        // 0. Sincronizar entrada remota antes de listar dispositivos y lotes (ej. git pull/fetch)
        self.transporte
            .sincronizar_entrada()
            .map_err(|e| e.to_string())?;

        let mut recibidos = 0usize;
        let mut rechazados = 0usize;
        let mut motivo_rechazos = Vec::new();

        // -------------------------------------------------------------
        // 1. Traer y 2. Fusionar lotes remotos de otros dispositivos
        // -------------------------------------------------------------
        let lotes_ya_procesados = persistencia_local::obtener_lotes_procesados(conn, &destino_id)
            .map_err(|e| e.to_string())?;
        let dispositivos = self
            .transporte
            .listar_dispositivos()
            .map_err(|e| e.to_string())?;

        let mut mapa_existentes = cargar_mapa_eventos(conn)?;

        for disp_remoto in &dispositivos {
            if disp_remoto == &self.dispositivo_id {
                continue;
            }

            let lotes_disp = self
                .transporte
                .listar_lotes_dispositivo(disp_remoto)
                .map_err(|e| e.to_string())?;
            let lotes_pendientes =
                crate::adaptadores::filtrar_lotes_no_procesados(&lotes_disp, &lotes_ya_procesados);

            for lote_id in lotes_pendientes {
                let datos_cifrados = self
                    .transporte
                    .leer_lote(disp_remoto, &lote_id)
                    .map_err(|e| e.to_string())?;

                // Rechazar lotes en claro: todo lote en sincronización debe ser contenedor CCBK
                if datos_cifrados.len() < 4 || &datos_cifrados[0..4] != infraestructura::MAGIC_BYTES
                {
                    return Err(format!(
                        "Lote remoto '{}' no contiene contenedor cifrado válido",
                        lote_id
                    ));
                }

                let payload_bytes =
                    infraestructura::desempaquetar_archivo_cifrado(&datos_cifrados, pass)?;

                // Validar completamente el contenido antes de modificar la base de datos
                let texto = String::from_utf8(payload_bytes)
                    .map_err(|e| format!("Error decodificando UTF-8 en lote {}: {}", lote_id, e))?;

                let mut eventos_candidatos = Vec::new();
                let mut lineas = texto.lines().peekable();

                // Validar encabezado si está presente
                if let Some(primera) = lineas.peek() {
                    let p = primera.trim();
                    if p.starts_with("CC_EXPORT_V") || p.starts_with("CC_BACKUP_V") {
                        let partes: Vec<&str> = p.split('|').collect();
                        if !partes.is_empty()
                            && partes[0] != "CC_EXPORT_V1"
                            && partes[0] != "CC_BACKUP_V1"
                        {
                            return Err(format!(
                                "Versión de formato no soportada (archivo tiene versión {}, aplicación soporta 1)",
                                partes[0]
                            ));
                        }
                        let _ = lineas.next(); // consumir encabezado válido
                    }
                }

                for (idx_linea, linea) in lineas.enumerate() {
                    let l = linea.trim();
                    if l.is_empty() {
                        continue;
                    }
                    let ev = serde_json::from_str::<EventoLibro>(l).map_err(|e| {
                        format!(
                            "Error de formato en lote {} línea {}: {}",
                            lote_id,
                            idx_linea + 1,
                            e
                        )
                    })?;
                    eventos_candidatos.push(ev);
                }

                // Aplicar eventos del lote y registrarlo como procesado dentro de una transacción
                let tx = conn
                    .unchecked_transaction()
                    .map_err(|e| format!("Error al iniciar transacción: {}", e))?;
                {
                    for candidato in eventos_candidatos {
                        match fusionar_evento(&mapa_existentes, candidato.clone()) {
                            ResultadoFusion::Aceptado => {
                                insertar_evento_directo(&tx, &candidato)?;
                                persistencia_local::registrar_eventos_publicados(
                                    &tx,
                                    &destino_id,
                                    &[candidato.id().to_string()],
                                    &lote_id,
                                )
                                .map_err(|e| e.to_string())?;
                                mapa_existentes.insert(candidato.id(), candidato);
                                recibidos += 1;
                            }
                            ResultadoFusion::YaExistente => {
                                // El evento ya existía idéntico localmente; marcar que el destino lo conoce
                                persistencia_local::registrar_eventos_publicados(
                                    &tx,
                                    &destino_id,
                                    &[candidato.id().to_string()],
                                    &lote_id,
                                )
                                .map_err(|e| e.to_string())?;
                            }
                            ResultadoFusion::RechazadoColision { id, motivo } => {
                                rechazados += 1;
                                motivo_rechazos
                                    .push(format!("Evento {} rechazado: {}", id, motivo));
                            }
                        }
                    }
                    persistencia_local::registrar_lote_procesado(
                        &tx,
                        &destino_id,
                        &lote_id,
                        disp_remoto,
                    )
                    .map_err(|e| e.to_string())?;
                }
                tx.commit()
                    .map_err(|e| format!("Error al confirmar lote en SQLite: {}", e))?;
            }
        }

        // -------------------------------------------------------------
        // 3. Enviar: empaquetar eventos locales no subidos
        // -------------------------------------------------------------
        let eventos_ya_publicados =
            persistencia_local::obtener_eventos_publicados(conn, &destino_id)
                .map_err(|e| e.to_string())?;
        let pendientes_subida = obtener_eventos_pendientes_subida(conn, &eventos_ya_publicados)?;

        let mut enviados = 0usize;
        let clave_lote_pend = format!("lote_pendiente_{}", destino_id);

        if !pendientes_subida.is_empty() {
            // Reutilizar lote pendiente si un intento previo falló antes de confirmar
            let lote_previo = persistencia_local::obtener_sync_config(conn, &clave_lote_pend)
                .ok()
                .flatten();
            let nombre_lote = match lote_previo {
                Some(ref n) if !n.trim().is_empty() => n.trim().to_string(),
                _ => {
                    let secuencia = persistencia_local::obtener_siguiente_secuencia_lote(conn)
                        .map_err(|e| e.to_string())?;
                    crate::adaptadores::generar_nombre_lote(&self.dispositivo_id, secuencia)
                }
            };

            let ids: Vec<String> = pendientes_subida.iter().map(|(id, _)| id.clone()).collect();
            let eventos_a_enviar: Vec<EventoLibro> =
                pendientes_subida.into_iter().map(|(_, ev)| ev).collect();

            let mut ndjson = format!(
                "CC_EXPORT_V1|{}|{}\n",
                chrono::Utc::now().to_rfc3339(),
                eventos_a_enviar.len()
            );
            for ev in &eventos_a_enviar {
                let linea = serde_json::to_string(ev)
                    .map_err(|e| format!("Error serializando evento: {}", e))?;
                ndjson.push_str(&linea);
                ndjson.push('\n');
            }

            let datos_a_escribir =
                infraestructura::empaquetar_archivo_cifrado(ndjson.as_bytes(), pass)?;

            self.transporte
                .escribir_lote(&nombre_lote, &datos_a_escribir)
                .map_err(|e| e.to_string())?;
            persistencia_local::guardar_sync_config(conn, &clave_lote_pend, &nombre_lote)
                .map_err(|e| e.to_string())?;

            // -------------------------------------------------------------
            // 4. Publicar: confirmar y empujar (si es Git)
            // -------------------------------------------------------------
            self.transporte
                .publicar_cambios()
                .map_err(|e| e.to_string())?;

            // Una vez confirmado en el destino, marcar eventos y lote como procesados
            persistencia_local::registrar_eventos_publicados(conn, &destino_id, &ids, &nombre_lote)
                .map_err(|e| e.to_string())?;
            persistencia_local::registrar_lote_procesado(
                conn,
                &destino_id,
                &nombre_lote,
                &self.dispositivo_id,
            )
            .map_err(|e| e.to_string())?;
            let _ = persistencia_local::guardar_sync_config(conn, &clave_lote_pend, "");

            enviados = eventos_a_enviar.len();
        } else {
            // Incluso sin eventos nuevos, asegurar publicación de commits pendientes en el transporte
            self.transporte
                .publicar_cambios()
                .map_err(|e| e.to_string())?;
        }

        // Actualizar última sincronización exitosa únicamente al completar el ciclo completo
        let fecha_ahora = chrono::Utc::now().to_rfc3339();
        persistencia_local::guardar_ultima_sincronizacion_destino(conn, &destino_id, &fecha_ahora)
            .map_err(|e| e.to_string())?;
        persistencia_local::guardar_sync_config(conn, "ultima_sincronizacion", &fecha_ahora)
            .map_err(|e| e.to_string())?;

        Ok(InformeSyncDto {
            enviados,
            recibidos,
            rechazados,
            fecha: fecha_ahora,
            motivo_rechazos,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_formatear_aviso_pendientes() {
        assert_eq!(
            formatear_aviso_pendientes(1, "Viaje a Mérida"),
            "Tienes 1 gasto pendiente de aplicar en Viaje a Mérida"
        );
        assert_eq!(
            formatear_aviso_pendientes(3, "Viaje a Mérida"),
            "Tienes 3 gastos pendientes de aplicar en Viaje a Mérida"
        );
        assert_eq!(formatear_aviso_pendientes(0, "Viaje a Mérida"), "");
    }
}
