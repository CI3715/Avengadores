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
    local_conn: &rusqlite::Connection,
    grupo_id: &str,
) -> Result<String, String> {
    let configurada = persistencia_local::obtener_categoria_grupo(local_conn, grupo_id)
        .map_err(|e| e.to_string())?;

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
#[allow(clippy::too_many_arguments)]
pub async fn sincronizar_todo(
    repo_mutex: &Mutex<RepositorioSqlite>,
    local_db_mutex: &Mutex<rusqlite::Connection>,
    cliente: &ClienteServidor,
    token: &str,
    reloj: &RelojSistema,
    generador_id: &GeneradorIdUuid,
    dispositivo: &str,
    usuario_id: &str,
) -> Result<SincronizacionResultadoDto, ErrorValidacionDto> {
    // Fase 1: Vaciado de cola offline (ESC-09). Si hay 401 ("sesion"), propaga directamente sin envolver.
    let despachados = vaciar_cola_offline(local_db_mutex, cliente, token).await?;

    // Fase 2: Descarga y aplicación de cambios remotos (RF-COM-10, INV-13, INV-15)
    let mut cursor_actual = {
        let repo = repo_mutex.lock().map_err(err_gral)?;
        repo.obtener_cursor(usuario_id).map_err(err_gral)?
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
            let local_conn = local_db_mutex.lock().map_err(err_gral)?;

            for ev in &resp.eventos {
                let cuenta_opt =
                    persistencia_local::obtener_cuenta_de_grupo(&local_conn, &ev.grupo_id)
                        .map_err(|e| {
                            err_gral(format!("Error en persistencia local de grupo: {}", e))
                        })?;

                let fecha_parsed = chrono::NaiveDate::parse_from_str(&ev.fecha, "%Y-%m-%d");

                if let (Some(cuenta_id_str), Ok(fecha)) = (cuenta_opt, fecha_parsed) {
                    if let Ok(cuenta_uuid) = uuid::Uuid::parse_str(&cuenta_id_str) {
                        let nombre_grupo = if ev.nombre_grupo.trim().is_empty() {
                            "Grupo".to_string()
                        } else {
                            ev.nombre_grupo.clone()
                        };

                        let categoria_grupo =
                            resolver_categoria_grupo_vigente(&repo, &local_conn, &ev.grupo_id)
                                .map_err(|e| {
                                    err_gral(format!(
                                        "Error al resolver categoría del grupo: {}",
                                        e
                                    ))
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

                        let cursor_siguiente = ev.posicion.max(cursor_actual);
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
                                cursor_siguiente,
                                &[cuota_dto],
                            )
                            .map_err(|e| {
                                err_gral(format!("Error al aplicar cuota al libro: {}", e))
                            })?;

                        cursor_actual = cursor_siguiente;
                        movimientos_nuevos += reporte_cuota.aplicados;
                        duplicados_ignorados += reporte_cuota.duplicados_ignorados;
                    } else {
                        persistencia_local::guardar_parte_pendiente(
                            &local_conn,
                            &ev.id,
                            &ev.grupo_id,
                            &serde_json::to_string(ev).unwrap_or_default(),
                        )
                        .map_err(|e| {
                            err_gral(format!("Error al guardar parte pendiente: {}", e))
                        })?;
                    }
                } else {
                    persistencia_local::guardar_parte_pendiente(
                        &local_conn,
                        &ev.id,
                        &ev.grupo_id,
                        &serde_json::to_string(ev).unwrap_or_default(),
                    )
                    .map_err(|e| err_gral(format!("Error al guardar parte pendiente: {}", e)))?;
                }
                total_eventos += 1;
            }

            if resp.nuevo_cursor > cursor_actual {
                repo.guardar_lote_con_cursor(usuario_id, cursor_actual, resp.nuevo_cursor, &[])
                    .map_err(|e| {
                        err_gral(format!("Error al avanzar cursor de sincronización: {}", e))
                    })?;
                cursor_actual = resp.nuevo_cursor;
            }
        }

        if !resp.quedan_mas {
            break;
        }
    }

    let ahora_iso = chrono::Utc::now().to_rfc3339();

    // Guardar timestamp de última sincronización exitosa y contar pendientes
    let pendientes = {
        let local_conn = local_db_mutex.lock().map_err(err_gral)?;
        persistencia_local::guardar_ultima_sincronizacion(&local_conn, &ahora_iso).map_err(
            |e| {
                err_gral(format!(
                    "Error al registrar timestamp de sincronización: {}",
                    e
                ))
            },
        )?;
        persistencia_local::listar_partes_pendientes(&local_conn)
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
#[allow(clippy::too_many_arguments)]
pub fn despachar_partes_pendientes_grupo(
    repo: &mut RepositorioSqlite,
    local_conn: &rusqlite::Connection,
    reloj: &RelojSistema,
    generador_id: &GeneradorIdUuid,
    dispositivo: &str,
    usuario_id: &str,
    grupo_id: &str,
    cuenta_id: &str,
) -> Result<usize, String> {
    let cuenta_uuid = uuid::Uuid::parse_str(cuenta_id)
        .map_err(|e| format!("Identificador de cuenta inválido: {}", e))?;

    let pendientes = persistencia_local::listar_partes_pendientes(local_conn)
        .map_err(|e| format!("Error al listar pendientes: {}", e))?;

    let categoria_grupo = resolver_categoria_grupo_vigente(repo, local_conn, grupo_id)?;

    let mut aplicadas = 0;
    for p in pendientes {
        if p.grupo_id != grupo_id {
            continue;
        }

        let ev = serde_json::from_str::<CambioEventoRemoto>(&p.evento_json).map_err(|e| {
            format!(
                "La cuota pendiente {} tiene formato inválido y no pudo aplicarse: {}",
                p.id, e
            )
        })?;
        let fecha = chrono::NaiveDate::parse_from_str(&ev.fecha, "%Y-%m-%d").map_err(|e| {
            format!(
                "La cuota pendiente {} tiene una fecha inválida ({}): {}",
                p.id, ev.fecha, e
            )
        })?;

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

        let cursor = repo.obtener_cursor(usuario_id).map_err(|e| e.to_string())?;
        let mut caso_uso =
            AplicarCuotaDeGrupoUseCase::nuevo(repo, reloj, generador_id, dispositivo);

        caso_uso
            .ejecutar(usuario_id, cursor, cursor, &[cuota_dto])
            .map_err(|e| format!("No se pudo aplicar cuota pendiente {}: {}", p.id, e))?;

        persistencia_local::eliminar_parte_pendiente(local_conn, &p.id)
            .map_err(|e| format!("Error al retirar cuota pendiente {}: {}", p.id, e))?;
        aplicadas += 1;
    }

    Ok(aplicadas)
}

// =========================================================================
// Sincronización Multi-Dispositivo Descentralizada (Entrega 8: RF-INT-03..07, RNF-10)
// =========================================================================

use aplicacion::puertos::TransporteSincronizacion;
use dominio::fusion::{fusionar_evento, ResultadoFusion};
use dominio::EventoLibro;
use std::collections::{HashMap, HashSet};

/// Informe detallado del resultado de sincronización multi-dispositivo (RF-INT-04, RNF-10).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InformeSyncDto {
    pub enviados: usize,
    pub recibidos: usize,
    pub rechazados: usize,
    pub fecha: String,
    pub motivo_rechazos: Vec<String>,
}

/// Estado previo capturado de SQLite local y del libro antes de iniciar I/O de transporte sin bloqueos.
pub struct ContextoSyncP2P {
    pub destino_id: String,
    pub eventos_locales: Vec<EventoLibro>,
    pub lotes_ya_procesados: HashSet<String>,
    pub eventos_ya_publicados: HashSet<String>,
    pub lote_previo: Option<String>,
    pub lote_previo_ids: Option<String>,
    pub secuencia_lote_nueva: Option<u64>,
}

/// Resultado de red/cifrado obtenido en segundo plano antes de persistir cambios en SQLite.
pub struct ResultadoTransporteP2P {
    pub destino_id: String,
    pub eventos_nuevos_aceptados: Vec<EventoLibro>,
    pub lotes_procesados: Vec<(String, String)>,
    pub eventos_conocidos_por_lote: Vec<(String, Vec<String>)>,
    pub lote_enviado: Option<(String, Vec<String>, String)>,
    pub limpiar_lote_pendiente: bool,
    pub enviados: usize,
    pub recibidos: usize,
    pub rechazados: usize,
    pub motivo_rechazos: Vec<String>,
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

    fn validar_frase_paso(&self) -> Result<&str, String> {
        self.frase_paso
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                "Se requiere frase de paso para la sincronización multi-dispositivo".to_string()
            })
    }

    /// Lee la instantánea necesaria del repositorio y DB local para liberar locks antes del transporte bloqueante (MI-18).
    pub fn preparar_contexto(
        &self,
        repo: &impl RepositorioLibro,
        local_conn: &rusqlite::Connection,
    ) -> Result<ContextoSyncP2P, String> {
        let _ = self.validar_frase_paso()?;
        persistencia_local::inicializar_tablas_locales(local_conn).map_err(|e| e.to_string())?;

        let destino_id = self.transporte.destino_id();
        let eventos_locales = repo.listar_eventos().map_err(|e| e.to_string())?;
        let lotes_ya_procesados =
            persistencia_local::obtener_lotes_procesados(local_conn, &destino_id)
                .map_err(|e| e.to_string())?;
        let eventos_ya_publicados =
            persistencia_local::obtener_eventos_publicados(local_conn, &destino_id)
                .map_err(|e| e.to_string())?;

        let clave_lote_pend = format!("lote_pendiente_{}", destino_id);
        let clave_lote_pend_ids = format!("lote_pendiente_ids_{}", destino_id);
        let lote_previo = persistencia_local::obtener_sync_config(local_conn, &clave_lote_pend)
            .ok()
            .flatten()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let lote_previo_ids =
            persistencia_local::obtener_sync_config(local_conn, &clave_lote_pend_ids)
                .ok()
                .flatten()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());

        let hay_pendientes_subida = eventos_locales
            .iter()
            .any(|ev| !eventos_ya_publicados.contains(&ev.id().to_string()));

        let secuencia_lote_nueva = if hay_pendientes_subida {
            Some(
                persistencia_local::obtener_siguiente_secuencia_lote(local_conn)
                    .map_err(|e| e.to_string())?,
            )
        } else {
            None
        };

        Ok(ContextoSyncP2P {
            destino_id,
            eventos_locales,
            lotes_ya_procesados,
            eventos_ya_publicados,
            lote_previo,
            lote_previo_ids,
            secuencia_lote_nueva,
        })
    }

    fn decodificar_lote_remoto(
        lote_id: &str,
        datos_cifrados: &[u8],
        pass: &str,
    ) -> Result<Vec<EventoLibro>, (bool, String)> {
        if datos_cifrados.len() < 4 || &datos_cifrados[0..4] != infraestructura::MAGIC_BYTES {
            return Err((
                false,
                format!(
                    "Lote remoto '{}' no contiene contenedor cifrado válido",
                    lote_id
                ),
            ));
        }

        let payload_bytes = infraestructura::desempaquetar_archivo_cifrado(datos_cifrados, pass)
            .map_err(|e| {
                let es_clave = e.contains("Frase de paso incorrecta");
                (es_clave, e)
            })?;

        let texto = String::from_utf8(payload_bytes).map_err(|e| {
            (
                false,
                format!("Error decodificando UTF-8 en lote {}: {}", lote_id, e),
            )
        })?;

        let mut eventos_candidatos = Vec::new();
        let mut lineas = texto.lines().peekable();

        if let Some(primera) = lineas.peek() {
            let p = primera.trim();
            if p.starts_with("CC_EXPORT_V") || p.starts_with("CC_BACKUP_V") {
                let partes: Vec<&str> = p.split('|').collect();
                if !partes.is_empty() && partes[0] != "CC_EXPORT_V1" && partes[0] != "CC_BACKUP_V1"
                {
                    return Err((
                        false,
                        format!(
                            "Versión de formato no soportada en lote {} ({})",
                            lote_id, partes[0]
                        ),
                    ));
                }
                let _ = lineas.next();
            }
        }

        for (idx_linea, linea) in lineas.enumerate() {
            let l = linea.trim();
            if l.is_empty() {
                continue;
            }
            let ev = serde_json::from_str::<EventoLibro>(l).map_err(|e| {
                (
                    false,
                    format!(
                        "Error de formato en lote {} línea {}: {}",
                        lote_id,
                        idx_linea + 1,
                        e
                    ),
                )
            })?;
            eventos_candidatos.push(ev);
        }

        Ok(eventos_candidatos)
    }

    /// Ejecuta toda la interacción de transporte y criptografía sin sostener locks sobre SQLite (MI-18, MI-29).
    pub fn ejecutar_transporte_y_fusion(
        &self,
        ctx: ContextoSyncP2P,
    ) -> Result<ResultadoTransporteP2P, String> {
        let pass = self.validar_frase_paso()?.to_string();

        // 0. Sincronizar entrada remota antes de listar dispositivos y lotes
        self.transporte
            .sincronizar_entrada()
            .map_err(|e| e.to_string())?;

        let mut recibidos = 0usize;
        let mut rechazados = 0usize;
        let mut motivo_rechazos = Vec::new();
        let mut eventos_nuevos_aceptados = Vec::new();
        let mut lotes_procesados = Vec::new();
        let mut eventos_conocidos_por_lote = Vec::new();
        let mut enviados_a_ocultar_de_subida = ctx.eventos_ya_publicados.clone();

        let mut mapa_existentes: HashMap<uuid::Uuid, EventoLibro> = ctx
            .eventos_locales
            .iter()
            .map(|e| (e.id(), e.clone()))
            .collect();

        // 1. Traer y 2. Fusionar lotes remotos de otros dispositivos
        let dispositivos = self
            .transporte
            .listar_dispositivos()
            .map_err(|e| e.to_string())?;

        for disp_remoto in &dispositivos {
            if disp_remoto == &self.dispositivo_id {
                continue;
            }

            let lotes_disp = self
                .transporte
                .listar_lotes_dispositivo(disp_remoto)
                .map_err(|e| e.to_string())?;
            let lotes_pendientes = crate::adaptadores::filtrar_lotes_no_procesados(
                &lotes_disp,
                &ctx.lotes_ya_procesados,
            );

            for lote_id in lotes_pendientes {
                let datos_cifrados = match self.transporte.leer_lote(disp_remoto, &lote_id) {
                    Ok(d) => d,
                    Err(e) => {
                        rechazados += 1;
                        motivo_rechazos.push(format!(
                            "Lote '{}' de '{}' ilegible: {}",
                            lote_id, disp_remoto, e
                        ));
                        continue;
                    }
                };

                let eventos_candidatos =
                    match Self::decodificar_lote_remoto(&lote_id, &datos_cifrados, &pass) {
                        Ok(evs) => evs,
                        Err((true, err)) => return Err(err),
                        Err((false, err)) => {
                            rechazados += 1;
                            motivo_rechazos.push(err);
                            continue;
                        }
                    };

                let mut ids_del_lote = Vec::new();
                for candidato in eventos_candidatos {
                    match fusionar_evento(&mapa_existentes, candidato.clone()) {
                        ResultadoFusion::Aceptado => {
                            let id_str = candidato.id().to_string();
                            enviados_a_ocultar_de_subida.insert(id_str.clone());
                            ids_del_lote.push(id_str);
                            mapa_existentes.insert(candidato.id(), candidato.clone());
                            eventos_nuevos_aceptados.push(candidato);
                            recibidos += 1;
                        }
                        ResultadoFusion::YaExistente => {
                            let id_str = candidato.id().to_string();
                            enviados_a_ocultar_de_subida.insert(id_str.clone());
                            ids_del_lote.push(id_str);
                        }
                        ResultadoFusion::RechazadoColision { id, motivo } => {
                            rechazados += 1;
                            motivo_rechazos.push(format!("Evento {} rechazado: {}", id, motivo));
                        }
                    }
                }

                if !ids_del_lote.is_empty() {
                    eventos_conocidos_por_lote.push((lote_id.clone(), ids_del_lote));
                }
                lotes_procesados.push((lote_id, disp_remoto.clone()));
            }
        }

        // 3. Enviar: empaquetar eventos locales propios no publicados todavía
        let mut pendientes_subida: Vec<(String, EventoLibro)> = ctx
            .eventos_locales
            .into_iter()
            .filter_map(|ev| {
                let id_str = ev.id().to_string();
                if !enviados_a_ocultar_de_subida.contains(&id_str) {
                    Some((id_str, ev))
                } else {
                    None
                }
            })
            .collect();
        pendientes_subida.sort_by_key(|(_, ev)| ev.timestamp());

        let mut enviados = 0usize;
        let mut lote_enviado = None;
        let mut limpiar_lote_pendiente = false;

        if !pendientes_subida.is_empty() {
            let ids: Vec<String> = pendientes_subida.iter().map(|(id, _)| id.clone()).collect();
            let ids_firma = ids.join(",");

            // Solo reutilizar el nombre de lote pendiente si el conjunto de eventos coincide exactamente (MI-29)
            let nombre_lote = match (&ctx.lote_previo, &ctx.lote_previo_ids) {
                (Some(previo), Some(prev_ids)) if prev_ids == &ids_firma => previo.clone(),
                _ => {
                    let seq = ctx.secuencia_lote_nueva.unwrap_or(1);
                    crate::adaptadores::generar_nombre_lote(&self.dispositivo_id, seq)
                }
            };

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
                infraestructura::empaquetar_archivo_cifrado(ndjson.as_bytes(), &pass)?;

            self.transporte
                .escribir_lote(&nombre_lote, &datos_a_escribir)
                .map_err(|e| e.to_string())?;

            // 4. Publicar cambios en remoto
            self.transporte
                .publicar_cambios()
                .map_err(|e| e.to_string())?;

            enviados = eventos_a_enviar.len();
            lote_enviado = Some((nombre_lote, ids, ids_firma));
        } else if ctx.lote_previo.is_some() {
            // Solo publicar cuando existe un lote pendiente sin empujar (MI-29)
            self.transporte
                .publicar_cambios()
                .map_err(|e| e.to_string())?;
            limpiar_lote_pendiente = true;
        }

        Ok(ResultadoTransporteP2P {
            destino_id: ctx.destino_id,
            eventos_nuevos_aceptados,
            lotes_procesados,
            eventos_conocidos_por_lote,
            lote_enviado,
            limpiar_lote_pendiente,
            enviados,
            recibidos,
            rechazados,
            motivo_rechazos,
        })
    }

    /// Confirma en repositorio y SQLite local los resultados de una ronda P2P sin re-ejecutar red.
    pub fn confirmar_resultados(
        &self,
        repo: &mut impl RepositorioLibro,
        local_conn: &rusqlite::Connection,
        res: ResultadoTransporteP2P,
    ) -> Result<InformeSyncDto, String> {
        for ev in &res.eventos_nuevos_aceptados {
            repo.guardar_evento(ev).map_err(|e| e.to_string())?;
        }

        let tx = local_conn
            .unchecked_transaction()
            .map_err(|e| format!("Error al iniciar transacción local sync P2P: {}", e))?;

        for (lote_id, ids) in &res.eventos_conocidos_por_lote {
            persistencia_local::registrar_eventos_publicados(&tx, &res.destino_id, ids, lote_id)
                .map_err(|e| e.to_string())?;
        }
        for (lote_id, disp_remoto) in &res.lotes_procesados {
            persistencia_local::registrar_lote_procesado(
                &tx,
                &res.destino_id,
                lote_id,
                disp_remoto,
            )
            .map_err(|e| e.to_string())?;
        }

        let clave_lote_pend = format!("lote_pendiente_{}", res.destino_id);
        let clave_lote_pend_ids = format!("lote_pendiente_ids_{}", res.destino_id);

        if let Some((nombre_lote, ids, _)) = &res.lote_enviado {
            persistencia_local::registrar_eventos_publicados(
                &tx,
                &res.destino_id,
                ids,
                nombre_lote,
            )
            .map_err(|e| e.to_string())?;
            persistencia_local::registrar_lote_procesado(
                &tx,
                &res.destino_id,
                nombre_lote,
                &self.dispositivo_id,
            )
            .map_err(|e| e.to_string())?;
            persistencia_local::guardar_sync_config(&tx, &clave_lote_pend, "")
                .map_err(|e| e.to_string())?;
            persistencia_local::guardar_sync_config(&tx, &clave_lote_pend_ids, "")
                .map_err(|e| e.to_string())?;
        } else if res.limpiar_lote_pendiente {
            persistencia_local::guardar_sync_config(&tx, &clave_lote_pend, "")
                .map_err(|e| e.to_string())?;
            persistencia_local::guardar_sync_config(&tx, &clave_lote_pend_ids, "")
                .map_err(|e| e.to_string())?;
        }

        let fecha_ahora = chrono::Utc::now().to_rfc3339();
        persistencia_local::guardar_ultima_sincronizacion_destino(
            &tx,
            &res.destino_id,
            &fecha_ahora,
        )
        .map_err(|e| e.to_string())?;
        persistencia_local::guardar_sync_config(&tx, "ultima_sincronizacion", &fecha_ahora)
            .map_err(|e| e.to_string())?;

        tx.commit()
            .map_err(|e| format!("Error confirmando estado local sync P2P: {}", e))?;

        Ok(InformeSyncDto {
            enviados: res.enviados,
            recibidos: res.recibidos,
            rechazados: res.rechazados,
            fecha: fecha_ahora,
            motivo_rechazos: res.motivo_rechazos,
        })
    }

    pub fn sincronizar_ahora(
        &self,
        repo: &mut impl RepositorioLibro,
        local_conn: &rusqlite::Connection,
    ) -> Result<InformeSyncDto, String> {
        let ctx = self.preparar_contexto(repo, local_conn)?;
        let res = self.ejecutar_transporte_y_fusion(ctx)?;
        self.confirmar_resultados(repo, local_conn, res)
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
