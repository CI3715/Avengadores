use aplicacion::casos_de_uso::{CrearCuentaCmd, CrearCuentaUseCase};
use aplicacion::puertos::RepositorioLibro;
use dominio::EventoLibro;
use infraestructura::{GeneradorIdUuid, RelojSistema, RepositorioSqlite};
use rust_decimal::Decimal;
use tauri_app_lib::cola_offline::despachador::{
    evaluar_reintento_cola, generar_clave_idempotencia, serializar_payload_offline,
};
use tauri_app_lib::servicios_remotos::CambioEventoRemoto;
use tauri_app_lib::sincronizacion::{
    asociar_cuenta_a_grupo, despachar_partes_pendientes_grupo, eliminar_de_cola,
    formatear_aviso_pendientes, guardar_en_cola_offline, guardar_parte_pendiente,
    inicializar_tablas_locales, listar_cola_offline, listar_partes_pendientes,
    obtener_cuenta_de_grupo,
};

#[test]
fn test_co_creacion_adr17_funciones_atomicas() {
    // 1. generar_clave_idempotencia() -> String (UUIDv4)
    let key1 = generar_clave_idempotencia();
    let key2 = generar_clave_idempotencia();
    assert_eq!(key1.len(), 36);
    assert_eq!(key2.len(), 36);
    assert_ne!(key1, key2);
    assert!(uuid::Uuid::parse_str(&key1).is_ok());

    // 2. serializar_payload_offline<T>(datos) -> Result<String, String>
    #[derive(serde::Serialize)]
    struct DatosPrueba {
        concepto: String,
        monto: u32,
    }
    let datos = DatosPrueba {
        concepto: "Almuerzo".to_string(),
        monto: 25,
    };
    let res = serializar_payload_offline(&datos);
    assert!(res.is_ok());
    assert!(res.unwrap().contains("\"concepto\":\"Almuerzo\""));

    // 3. evaluar_reintento_cola(status: u16) -> (bool, &'static str)
    assert_eq!(evaluar_reintento_cola(400), (false, "Error cliente"));
    assert_eq!(evaluar_reintento_cola(409), (false, "Error cliente"));
    assert_eq!(evaluar_reintento_cola(500), (true, "Error servidor"));
    assert_eq!(evaluar_reintento_cola(503), (true, "Error servidor"));
    assert_eq!(evaluar_reintento_cola(200), (false, "Inesperado"));

    // 4. formatear_aviso_pendientes(cantidad: usize, grupo: &str) -> String
    assert_eq!(
        formatear_aviso_pendientes(1, "Viaje a Mérida"),
        "Tienes 1 gasto pendiente de aplicar en Viaje a Mérida"
    );
    assert_eq!(
        formatear_aviso_pendientes(2, "Viaje a Mérida"),
        "Tienes 2 gastos pendientes de aplicar en Viaje a Mérida"
    );
    assert_eq!(formatear_aviso_pendientes(0, "Viaje a Mérida"), "");
}

#[test]
fn test_persistencia_local_cola_offline_y_mapeo_grupo() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    inicializar_tablas_locales(&conn).unwrap();

    // INV-18: Mapeo grupo -> cuenta
    assert_eq!(obtener_cuenta_de_grupo(&conn, "grupo-1").unwrap(), None);
    asociar_cuenta_a_grupo(&conn, "grupo-1", "cuenta-100").unwrap();
    assert_eq!(
        obtener_cuenta_de_grupo(&conn, "grupo-1").unwrap(),
        Some("cuenta-100".to_string())
    );

    // RNF-17 / ESC-09: Cola offline con Idempotency-Key
    let key = generar_clave_idempotencia();
    guardar_en_cola_offline(&conn, &key, "grupo-1", r#"{"monto":50}"#).unwrap();

    let items = listar_cola_offline(&conn).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].idempotency_key, key);
    assert_eq!(items[0].grupo_id, "grupo-1");
    assert_eq!(items[0].estado, "PENDIENTE");

    // Eliminar de cola tras envío exitoso
    eliminar_de_cola(&conn, &items[0].id).unwrap();
    let vacia = listar_cola_offline(&conn).unwrap();
    assert!(vacia.is_empty());
}

#[test]
fn test_partes_pendientes_y_despacho_reactivo_al_asignar_cuenta() {
    let mut repo = RepositorioSqlite::abrir_en_memoria().unwrap();
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    inicializar_tablas_locales(&conn).unwrap();
    let reloj = RelojSistema;
    let generador_id = GeneradorIdUuid;
    let dispositivo = "test-desktop";
    let usuario_id = "user-beto";

    // Crear cuenta personal activa en USD
    let mut caso_cuenta = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador_id, dispositivo);
    let cuenta_dto = caso_cuenta
        .ejecutar(CrearCuentaCmd {
            nombre: "Efectivo USD".to_string(),
            tipo: "efectivo".to_string(),
            moneda: "USD".to_string(),
            saldo_inicial: Decimal::new(20000, 2), // 200.00
        })
        .unwrap();

    // Simular que llega una parte de grupo sin cuenta asignada (RF-COM-10)
    let evento_remoto = CambioEventoRemoto {
        id: "evt-hotel-1".to_string(),
        posicion: 1,
        grupo_id: "grupo-merida".to_string(),
        gasto_id: "gasto-hotel".to_string(),
        nombre_grupo: "Viaje a Mérida".to_string(),
        concepto: "Hotel Mérida".to_string(),
        monto: Decimal::new(3333, 2), // 33.33
        moneda: "USD".to_string(),
        fecha: "2026-11-21".to_string(),
        incluye_redondeo: false,
        creado_en: "2026-11-21T10:00:00Z".to_string(),
    };

    guardar_parte_pendiente(
        &conn,
        &evento_remoto.id,
        &evento_remoto.grupo_id,
        &serde_json::to_string(&evento_remoto).unwrap(),
    )
    .unwrap();

    let pendientes = listar_partes_pendientes(&conn).unwrap();
    assert_eq!(pendientes.len(), 1);
    assert_eq!(pendientes[0].grupo_id, "grupo-merida");

    // Usuario asocia cuenta al grupo y se despachan las pendientes reactivamente
    let aplicadas = despachar_partes_pendientes_grupo(
        &mut repo,
        &conn,
        &reloj,
        &generador_id,
        dispositivo,
        usuario_id,
        "grupo-merida",
        &cuenta_dto.id,
    )
    .unwrap();

    assert_eq!(aplicadas, 1);

    // Verificar que la parte pendiente fue eliminada de la bandeja
    let pendientes = listar_partes_pendientes(&conn).unwrap();
    assert!(pendientes.is_empty());

    // Verificar que en el libro se generó exactamente un GastoDeGrupoAplicado (INV-13, INV-15)
    let eventos = repo.listar_eventos().unwrap();
    let gastos_grupo: Vec<_> = eventos
        .into_iter()
        .filter(|e| matches!(e, EventoLibro::GastoDeGrupoAplicado(_)))
        .collect();

    assert_eq!(gastos_grupo.len(), 1);
    if let EventoLibro::GastoDeGrupoAplicado(g) = &gastos_grupo[0] {
        assert_eq!(g.evento_servidor_id, "evt-hotel-1");
        assert_eq!(g.monto.cantidad, Decimal::new(3333, 2));
        assert_eq!(g.cuenta_id.to_string(), cuenta_dto.id);
    }

    // Si se reintenta despachar el mismo evento (idempotencia INV-13, INV-15), no se duplica
    let aplicadas_segunda_vez = despachar_partes_pendientes_grupo(
        &mut repo,
        &conn,
        &reloj,
        &generador_id,
        dispositivo,
        usuario_id,
        "grupo-merida",
        &cuenta_dto.id,
    )
    .unwrap();
    assert_eq!(aplicadas_segunda_vez, 0);

    let eventos_despues = repo.listar_eventos().unwrap();
    let gastos_grupo_despues: Vec<_> = eventos_despues
        .into_iter()
        .filter(|e| matches!(e, EventoLibro::GastoDeGrupoAplicado(_)))
        .collect();
    assert_eq!(gastos_grupo_despues.len(), 1);
}

#[test]
fn test_sincronizar_todo_multiples_cuotas_en_un_lote_avanza_cursor_correctamente() {
    use aplicacion::puertos::RepositorioSincronizacion;
    use std::io::{BufRead, BufReader, Write};
    use std::net::{Ipv4Addr, TcpListener};
    use std::sync::Mutex;
    use std::thread;
    use tauri_app_lib::servicios_remotos::ClienteServidor;
    use tauri_app_lib::sincronizacion::sincronizar_todo;

    let mut repo = RepositorioSqlite::abrir_en_memoria().unwrap();
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    inicializar_tablas_locales(&conn).unwrap();
    let reloj = RelojSistema;
    let generador_id = GeneradorIdUuid;
    let dispositivo = "test-desktop";

    let mut caso_cuenta = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador_id, dispositivo);
    let cuenta_dto = caso_cuenta
        .ejecutar(CrearCuentaCmd {
            nombre: "Banco USD".to_string(),
            tipo: "banco".to_string(),
            moneda: "USD".to_string(),
            saldo_inicial: Decimal::new(50000, 2),
        })
        .unwrap();
    asociar_cuenta_a_grupo(&conn, "grp-1", &cuenta_dto.id).unwrap();

    let repo_mutex = Mutex::new(repo);
    let local_db_mutex = Mutex::new(conn);

    // Servidor mock: primera respuesta devuelve 2 cuotas seguidas (pos 1 y 2) y nuevo_cursor=3; segunda vacía.
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = thread::spawn(move || {
        for idx in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(&stream);
            let mut line = String::new();
            while reader.read_line(&mut line).unwrap() > 0 {
                if line == "\r\n" {
                    break;
                }
                line.clear();
            }
            let body = if idx == 0 {
                r#"{"eventos":[
                    {"id":"ev-1","posicion":1,"grupo_id":"grp-1","gasto_id":"g-1","nombre_grupo":"Viaje","concepto":"Taxi","monto":"10.00","moneda":"USD","fecha":"2026-11-20","incluye_redondeo":false,"creado_en":"2026-11-20T10:00:00Z"},
                    {"id":"ev-2","posicion":2,"grupo_id":"grp-1","gasto_id":"g-2","nombre_grupo":"Viaje","concepto":"Café","monto":"5.50","moneda":"USD","fecha":"2026-11-20","incluye_redondeo":true,"creado_en":"2026-11-20T10:05:00Z"}
                ],"nuevo_cursor":3,"quedan_mas":false}"#
            } else {
                r#"{"eventos":[],"nuevo_cursor":3,"quedan_mas":false}"#
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(resp.as_bytes()).unwrap();
        }
    });

    let cliente = ClienteServidor::nuevo(format!("http://{}", addr));
    let resultado = tauri::async_runtime::block_on(sincronizar_todo(
        &repo_mutex,
        &local_db_mutex,
        &cliente,
        "tok",
        &reloj,
        &generador_id,
        dispositivo,
        "user-1",
    ))
    .unwrap();
    drop(handle);

    assert_eq!(resultado.eventos_procesados, 2);
    assert_eq!(resultado.movimientos_nuevos, 2);
    assert_eq!(resultado.nuevo_cursor, 3);
    assert_eq!(
        repo_mutex.lock().unwrap().obtener_cursor("user-1").unwrap(),
        3
    );
}
