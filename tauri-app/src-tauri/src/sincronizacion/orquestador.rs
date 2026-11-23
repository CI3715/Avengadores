use aplicacion::casos_de_uso::{AplicarCuotaDeGrupoDto, AplicarCuotaDeGrupoUseCase};
use aplicacion::dtos::ErrorValidacionDto;
use aplicacion::puertos::RepositorioSincronizacion;
use infraestructura::{GeneradorIdUuid, RelojSistema, RepositorioSqlite};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

use crate::cola_offline::despachador::vaciar_cola_offline;
use crate::servicios_remotos::{CambioEventoRemoto, ClienteServidor};
use super::persistencia_local;

fn err_gral(m: impl ToString) -> ErrorValidacionDto {
    ErrorValidacionDto {
        campo: "general".to_string(),
        mensaje: m.to_string(),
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
        let resp = cliente
            .obtener_cambios(token, cursor_actual)
            .await?;

        if resp.eventos.is_empty() {
            break;
        }

        {
            let mut repo = repo_mutex.lock().map_err(err_gral)?;
            for ev in &resp.eventos {
                let cuenta_opt = {
                    let conn = repo.conexion_mutex().lock().map_err(err_gral)?;
                    persistencia_local::obtener_cuenta_de_grupo(&conn, &ev.grupo_id)
                        .map_err(|e| err_gral(format!("Error en persistencia local de grupo: {}", e)))?
                };

                let fecha_parsed = chrono::NaiveDate::parse_from_str(&ev.fecha, "%Y-%m-%d");

                if let (Some(cuenta_id_str), Ok(fecha)) = (cuenta_opt, fecha_parsed) {
                    if let Ok(cuenta_uuid) = uuid::Uuid::parse_str(&cuenta_id_str) {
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
                        };

                        let mut caso_uso =
                            AplicarCuotaDeGrupoUseCase::nuevo(&mut *repo, reloj, generador_id, dispositivo);
                        let reporte_cuota = caso_uso
                            .ejecutar_con_metricas(usuario_id, cursor_actual, ev.posicion, &[cuota_dto])
                            .map_err(|e| err_gral(format!("Error al aplicar cuota al libro: {}", e)))?;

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
                        .map_err(|e| err_gral(format!("Error al guardar parte pendiente: {}", e)))?;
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
                .map_err(|e| err_gral(format!("Error al avanzar cursor de sincronización: {}", e)))?;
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
        persistencia_local::guardar_ultima_sincronizacion(&conn, &ahora_iso)
            .map_err(|e| err_gral(format!("Error al registrar timestamp de sincronización: {}", e)))?;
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
                    };

                    let cursor = repo.obtener_cursor(usuario_id).unwrap_or(0);
                    let mut caso_uso =
                        AplicarCuotaDeGrupoUseCase::nuevo(repo, reloj, generador_id, dispositivo);

                    if caso_uso.ejecutar(usuario_id, cursor, cursor, &[cuota_dto]).is_ok() {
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
