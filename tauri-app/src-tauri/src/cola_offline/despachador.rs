//! Motor de reintentos y despacho secuencial de la cola offline (RNF-17, ESC-09).
//!
//! Despacha las operaciones encoladas enviando el encabezado `Idempotency-Key` y
//! gestiona respuestas cliente/servidor de forma tolerante a fallos.

use aplicacion::dtos::ErrorValidacionDto;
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
        429 | 500..=599 => (true, "Error servidor"),
        400..=499 => (false, "Error cliente"),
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
/// 2. Si la sesión venció (401 / campo "sesion"), aborta inmediatamente SIN marcar elementos como FALLIDO.
/// 3. Si el servidor rechaza por error de negocio (4xx distinto de 401/429), la operación se marca FALLIDO
///    sin bloquear las siguientes operaciones válidas.
/// 4. Si ocurre un error transitorio de red/5xx/429, detiene el bucle conservando la cola PENDIENTE.
fn err_sis(e: impl std::fmt::Display) -> ErrorValidacionDto {
    ErrorValidacionDto {
        campo: "general".into(),
        mensaje: e.to_string(),
    }
}

pub async fn vaciar_cola_offline(
    local_db_mutex: &Mutex<rusqlite::Connection>,
    cliente: &ClienteServidor,
    token: &str,
) -> Result<ReporteDespachoCola, ErrorValidacionDto> {
    let items = {
        let conn = local_db_mutex.lock().map_err(err_sis)?;
        listar_gastos_offline_pendientes(&conn)
            .map_err(|e| err_sis(format!("Error al consultar cola offline: {}", e)))?
    };

    let mut reporte = ReporteDespachoCola::default();

    for op in items {
        let payload: RegistrarGastoRemoto = match serde_json::from_str(&op.payload_json) {
            Ok(p) => p,
            Err(e) => {
                let conn = local_db_mutex.lock().map_err(err_sis)?;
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
            .registrar_gasto_con_idempotencia_detallado(
                token,
                &op.grupo_id,
                &payload,
                Some(&op.idempotency_key),
            )
            .await
        {
            Ok(_) => {
                let conn = local_db_mutex.lock().map_err(err_sis)?;
                eliminar_gasto_offline(&conn, &op.id)
                    .map_err(|e| err_sis(format!("Error al limpiar elemento de cola: {}", e)))?;
                reporte.exitosos += 1;
            }
            Err(err) => {
                if err.status == Some(401) || err.dto.campo == "sesion" {
                    return Err(err.dto);
                }

                if err.es_error_red || err.es_deserializacion {
                    reporte.errores_transitorios = true;
                    break;
                }

                let status_efectivo = err.status.unwrap_or(400);
                let (reintentar, _motivo) = evaluar_reintento_cola(status_efectivo);

                if reintentar {
                    reporte.errores_transitorios = true;
                    break;
                } else {
                    let conn = local_db_mutex.lock().map_err(err_sis)?;
                    let _ = marcar_gasto_offline_fallido(&conn, &op.id, &err.dto.mensaje);
                    reporte.descartados += 1;
                    reporte.avisos.push(format!(
                        "Gasto en grupo {} rechazado: {}",
                        op.grupo_id, err.dto.mensaje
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
    fn test_serializar_payload_offline_error() {
        struct NoSerializable;
        impl serde::Serialize for NoSerializable {
            fn serialize<S: serde::Serializer>(&self, _s: S) -> Result<S::Ok, S::Error> {
                Err(serde::ser::Error::custom("tipo no serializable"))
            }
        }

        let resultado = serializar_payload_offline(&NoSerializable);
        assert!(resultado.is_err());
        assert!(resultado
            .unwrap_err()
            .contains("Error al serializar los datos"));
    }

    #[test]
    fn test_evaluar_reintento_cola() {
        // Errores 4xx de negocio -> No reintentar (error cliente)
        assert_eq!(evaluar_reintento_cola(400), (false, "Error cliente"));
        assert_eq!(evaluar_reintento_cola(404), (false, "Error cliente"));
        assert_eq!(evaluar_reintento_cola(409), (false, "Error cliente"));
        assert_eq!(evaluar_reintento_cola(422), (false, "Error cliente"));

        // 429 y 5xx -> Reintentar (error transitorio / límite)
        assert_eq!(evaluar_reintento_cola(429), (true, "Error servidor"));
        assert_eq!(evaluar_reintento_cola(500), (true, "Error servidor"));
        assert_eq!(evaluar_reintento_cola(503), (true, "Error servidor"));

        // Otros -> Inesperado
        assert_eq!(evaluar_reintento_cola(200), (false, "Inesperado"));
        assert_eq!(evaluar_reintento_cola(301), (false, "Inesperado"));
    }

    #[test]
    fn test_vaciar_cola_offline_propaga_sesion_y_diferencia_500_de_422() {
        use crate::sincronizacion::persistencia_local::{
            guardar_en_cola_offline, inicializar_tablas_locales,
        };
        use std::io::{BufRead, BufReader, Write};
        use std::net::{Ipv4Addr, TcpListener};
        use std::thread;

        let preparar_conn = || {
            let conn = rusqlite::Connection::open_in_memory().unwrap();
            inicializar_tablas_locales(&conn).unwrap();
            let payload = serde_json::json!({
                "concepto": "Cena",
                "monto": "50.00",
                "fecha": "2026-11-20",
                "pagado_por": "u1",
                "regla": "PARTES_IGUALES",
                "participantes": [{ "usuario_id": "u1", "valor": null }]
            })
            .to_string();
            guardar_en_cola_offline(&conn, "key-1", "grupo-1", &payload).unwrap();
            Mutex::new(conn)
        };

        let responder_http = |status_line: &str, body: &str| -> (String, thread::JoinHandle<()>) {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            let addr = listener.local_addr().unwrap();
            let status_owned = status_line.to_string();
            let body_owned = body.to_string();
            let h = thread::spawn(move || {
                let (mut s, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(&s);
                let mut line = String::new();
                while reader.read_line(&mut line).unwrap() > 0 {
                    if line == "\r\n" {
                        break;
                    }
                    line.clear();
                }
                let resp = format!(
                    "HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    status_owned,
                    body_owned.len(),
                    body_owned
                );
                let _ = s.write_all(resp.as_bytes());
            });
            (format!("http://{}", addr), h)
        };

        // 1) HTTP 401 -> propaga campo "sesion" sin marcar FALLIDO
        let db_401 = preparar_conn();
        let (url_401, h_401) = responder_http("401 Unauthorized", r#"{"mensaje":"expirado"}"#);
        let err_401 = tauri::async_runtime::block_on(vaciar_cola_offline(
            &db_401,
            &ClienteServidor::nuevo(url_401),
            "tok",
        ))
        .unwrap_err();
        h_401.join().unwrap();
        assert_eq!(err_401.campo, "sesion");
        let pendientes_401 = listar_gastos_offline_pendientes(&db_401.lock().unwrap()).unwrap();
        assert_eq!(pendientes_401.len(), 1);

        // 2) HTTP 500 -> transitorio, se conserva PENDIENTE
        let db_500 = preparar_conn();
        let (url_500, h_500) =
            responder_http("500 Internal Server Error", r#"{"mensaje":"caido"}"#);
        let rep_500 = tauri::async_runtime::block_on(vaciar_cola_offline(
            &db_500,
            &ClienteServidor::nuevo(url_500),
            "tok",
        ))
        .unwrap();
        h_500.join().unwrap();
        assert!(rep_500.errores_transitorios);
        assert_eq!(rep_500.descartados, 0);
        assert_eq!(
            listar_gastos_offline_pendientes(&db_500.lock().unwrap())
                .unwrap()
                .len(),
            1
        );

        // 3) HTTP 422 -> rechazo definitivo de negocio (marca FALLIDO)
        let db_422 = preparar_conn();
        let (url_422, h_422) = responder_http(
            "422 Unprocessable Entity",
            r#"{"campo":"monto","mensaje":"Regla inválida"}"#,
        );
        let rep_422 = tauri::async_runtime::block_on(vaciar_cola_offline(
            &db_422,
            &ClienteServidor::nuevo(url_422),
            "tok",
        ))
        .unwrap();
        h_422.join().unwrap();
        assert!(!rep_422.errores_transitorios);
        assert_eq!(rep_422.descartados, 1);
        assert!(listar_gastos_offline_pendientes(&db_422.lock().unwrap())
            .unwrap()
            .is_empty());
    }
}
