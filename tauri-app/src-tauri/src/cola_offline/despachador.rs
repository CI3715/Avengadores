//! Motor de reintentos y despacho secuencial de la cola offline (RNF-17, ESC-09).
//!
//! Despacha las operaciones encoladas enviando el encabezado `Idempotency-Key` y
//! gestiona respuestas cliente/servidor de forma tolerante a fallos.

use infraestructura::RepositorioSqlite;
use std::sync::Mutex;

use crate::servicios_remotos::{ClienteServidor, RegistrarGastoRemoto};
use crate::sincronizacion::persistencia_local::{
    eliminar_gasto_offline, listar_gastos_offline_pendientes, marcar_gasto_offline_fallido,
};

///funcion creada con la IA pi
/// Genera una clave de idempotencia irrepetible UUIDv4 en minúsculas (RNF-17, ESC-09).
pub fn generar_clave_idempotencia() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// funcion creada con la IA pi
/// Serializa datos offline usando serde_json
pub fn serializar_payload_offline<T: serde::Serialize>(datos: &T) -> Result<String, String> {
    serde_json::to_string(datos)
        .map_err(|error| format!("Error al serializar los datos: {}", error))
}

/// funcion creada con la IA pi
/// Evalúa el código de estado HTTP para clasificar si un fallo en cola debe reintentarse o descartarse.
pub fn evaluar_reintento_cola(status: u16) -> (bool, &'static str) {
    match status {
        400..=499 => (false, "Error cliente"),
        500..=599 => (true, "Error servidor"),
        _ => (false, "Inesperado"),
    }
}

/// Resumen del vaciado de operaciones de la cola offline.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReporteDespachoCola {
    pub exitosos: usize,
    pub descartados: usize,
    pub errores_transitorios: bool,
    pub avisos: Vec<String>,
}

/// Despacha secuencialmente los gastos de grupo encolados sin conexión.
///
/// Reglas de tolerancia a fallos (ESC-09):
/// 1. Si el servidor responde exitoso (200 o 201), se elimina la operación de la cola.
/// 2. Si el servidor rechaza por error de negocio (4xx), la operación sale de la cola
///    y se registra un aviso para el usuario sin bloquear las siguientes operaciones válidas.
/// 3. Si ocurre un error transitorio de red (servidor apagado o timeout), se detiene
///    el bucle de despacho hasta la siguiente señal de conexión.
pub async fn vaciar_cola_offline(
    repo_mutex: &Mutex<RepositorioSqlite>,
    cliente: &ClienteServidor,
    token: &str,
) -> Result<ReporteDespachoCola, String> {
    let items = {
        let repo = repo_mutex.lock().map_err(|e| e.to_string())?;
        let conn = repo.conexion_mutex().lock().map_err(|e| e.to_string())?;
        listar_gastos_offline_pendientes(&conn)
            .map_err(|e| format!("Error al consultar cola offline: {}", e))?
    };

    let mut reporte = ReporteDespachoCola::default();

    for op in items {
        let payload: RegistrarGastoRemoto = match serde_json::from_str(&op.payload_json) {
            Ok(p) => p,
            Err(e) => {
                let repo = repo_mutex.lock().map_err(|e| e.to_string())?;
                let conn = repo.conexion_mutex().lock().map_err(|e| e.to_string())?;
                let motivo = format!("Formato de payload inválido: {}", e);
                let _ = marcar_gasto_offline_fallido(&conn, &op.id, &motivo);
                reporte.descartados += 1;
                reporte.avisos.push(format!(
                    "Gasto {} descartado por formato inválido: {}",
                    op.id, e
                ));
                continue;
            }
        };

        match cliente
            .registrar_gasto_con_idempotencia(
                token,
                &op.grupo_id,
                &payload,
                Some(&op.idempotency_key),
            )
            .await
        {
            Ok(_) => {
                let repo = repo_mutex.lock().map_err(|e| e.to_string())?;
                let conn = repo.conexion_mutex().lock().map_err(|e| e.to_string())?;
                eliminar_gasto_offline(&conn, &op.id)
                    .map_err(|e| format!("Error al limpiar elemento de cola: {}", e))?;
                reporte.exitosos += 1;
            }
            Err(err) => {
                let es_error_servidor = err.campo == "servidor";
                let (reintentar, _motivo) = if es_error_servidor {
                    (true, "Error servidor")
                } else {
                    evaluar_reintento_cola(400) // Rechazo definitivo de cliente/negocio
                };

                if reintentar {
                    reporte.errores_transitorios = true;
                    break;
                } else {
                    let repo = repo_mutex.lock().map_err(|e| e.to_string())?;
                    let conn = repo.conexion_mutex().lock().map_err(|e| e.to_string())?;
                    let _ = marcar_gasto_offline_fallido(&conn, &op.id, &err.mensaje);
                    reporte.descartados += 1;
                    reporte.avisos.push(format!(
                        "Gasto en grupo {} rechazado: {}",
                        op.grupo_id, err.mensaje
                    ));
                }
            }
        }
    }

    Ok(reporte)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    /// test hecho con la IA pi
    fn test_generar_clave_idempotencia() {
        let clave = generar_clave_idempotencia();

        // Verificar que no sea vacía
        assert!(!clave.is_empty(), "La clave no debe ser vacía");

        // Verificar que tenga exactamente 36 caracteres
        assert_eq!(
            clave.len(),
            36,
            "La clave debe tener exactamente 36 caracteres"
        );

        // Verificar que esté en minúsculas (UUIDv4 en formato estándar ya es minúscula)
        assert_eq!(clave, clave.to_lowercase());
    }

    #[test]
    /// test generado con la IA pi
    fn test_serializar_payload_offline() {
        let datos = serde_json::json!({
            "nombre": "Juan",
            "edad": 30
        });

        let resultado = serializar_payload_offline(&datos);
        assert!(resultado.is_ok());

        let serialized = resultado.unwrap();
        assert!(serialized.contains("Juan"));
        assert!(serialized.contains("30"));
    }

    #[test]
    /// test generado con la IA pi
    fn test_serializar_payload_offline_error() {
        struct FalloDeliberado;
        impl serde::Serialize for FalloDeliberado {
            fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                Err(serde::ser::Error::custom("fallo deliberado de prueba"))
            }
        }
        let error = serializar_payload_offline(&FalloDeliberado).unwrap_err();
        assert!(error.contains("fallo deliberado de prueba"));
    }

    #[test]
    fn test_evaluar_reintento_cola() {
        // Errores 4xx -> No reintentar (error cliente)
        assert_eq!(evaluar_reintento_cola(400), (false, "Error cliente"));
        assert_eq!(evaluar_reintento_cola(404), (false, "Error cliente"));
        assert_eq!(evaluar_reintento_cola(409), (false, "Error cliente"));

        // Errores 5xx -> Reintentar (error servidor transitorio)
        assert_eq!(evaluar_reintento_cola(500), (true, "Error servidor"));
        assert_eq!(evaluar_reintento_cola(503), (true, "Error servidor"));

        // Otros -> Inesperado
        assert_eq!(evaluar_reintento_cola(200), (false, "Inesperado"));
        assert_eq!(evaluar_reintento_cola(301), (false, "Inesperado"));
    }
}
