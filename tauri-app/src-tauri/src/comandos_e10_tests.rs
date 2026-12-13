use super::*;
use serde_json::{json, Value};

fn estado_prueba() -> AppState {
    let local_db = rusqlite::Connection::open_in_memory().unwrap();
    sincronizacion::inicializar_tablas_locales(&local_db).unwrap();
    AppState {
        repo: Mutex::new(RepositorioSqlite::abrir_en_memoria().unwrap()),
        local_db: Mutex::new(local_db),
        reloj: RelojSistema,
        generador_id: GeneradorIdUuid,
        dispositivo: "prueba-comandos-e10".into(),
        cliente_servidor: ClienteServidor::default(),
        indice_sugerencias: Mutex::new(None),
    }
}

fn invocar_con_estado(comando: &str, payload: Value, estado: AppState) -> Result<Value, Value> {
    let app = tauri::test::mock_builder()
        .manage(estado)
        .invoke_handler(tauri::generate_handler![
            consultar_evolucion_patrimonio,
            consultar_evolucion_mensual,
            consultar_gasto_por_categoria,
        ])
        .build(tauri::test::mock_context(tauri::test::noop_assets()))
        .unwrap();

    let ventana = tauri::WebviewWindowBuilder::new(&app, "main", tauri::WebviewUrl::default())
        .build()
        .unwrap();

    tauri::test::get_ipc_response(
        &ventana,
        tauri::webview::InvokeRequest {
            cmd: comando.into(),
            callback: tauri::ipc::CallbackFn(0),
            error: tauri::ipc::CallbackFn(1),
            url: if cfg!(any(windows, target_os = "android")) {
                "http://tauri.localhost"
            } else {
                "tauri://localhost"
            }
            .parse()
            .unwrap(),
            body: tauri::ipc::InvokeBody::Json(json!({"payload": payload})),
            headers: Default::default(),
            invoke_key: tauri::test::INVOKE_KEY.to_string(),
        },
    )
    .map(|respuesta| respuesta.deserialize::<Value>().unwrap())
}

#[test]
fn comandos_de_evolucion_responden_por_ipc() {
    for comando in [
        "consultar_evolucion_patrimonio",
        "consultar_evolucion_mensual",
    ] {
        let respuesta = invocar(
            comando,
            json!({
                "desde": "2026-11-01",
                "hasta": "2026-11-30",
                "cuenta_id": null
            }),
        )
        .unwrap();

        assert_eq!(respuesta["desde"], "2026-11-01");
        assert_eq!(respuesta["hasta"], "2026-11-30");
        assert_eq!(respuesta["hay_datos"], false);
    }
}

#[test]
fn comandos_de_evolucion_rechazan_rango_invertido() {
    for comando in [
        "consultar_evolucion_patrimonio",
        "consultar_evolucion_mensual",
    ] {
        let error = invocar(
            comando,
            json!({
                "desde": "2026-12-01",
                "hasta": "2026-11-01",
                "cuenta_id": null
            }),
        )
        .unwrap_err();

        assert!(
            error
                .to_string()
                .contains("La fecha inicial debe ser anterior o igual a la final."),
            "{error}"
        );
    }
}

fn invocar(comando: &str, payload: Value) -> Result<Value, Value> {
    invocar_con_estado(comando, payload, estado_prueba())
}
#[test]
fn gasto_por_categoria_expone_subcategoria_y_presupuesto() {
    use aplicacion::puertos::RepositorioLibro;
    use chrono::{NaiveDate, TimeZone, Utc};
    use dominio::{
        CategoriaCreada, CodigoMoneda, CuentaCreada, EventoLibro, Monto, MovimientoRegistrado,
        PresupuestoDefinido, TipoCategoria, TipoCuenta, TipoMovimiento,
    };
    use rust_decimal::Decimal;
    use uuid::Uuid;

    let estado = estado_prueba();
    let cuenta_id = Uuid::from_u128(100);
    let subcategoria_id = Uuid::from_u128(101);
    let timestamp = Utc.with_ymd_and_hms(2026, 11, 1, 0, 0, 0).unwrap();

    {
        let mut repo = estado.repo.lock().unwrap();

        let eventos = [
            EventoLibro::CuentaCreada(CuentaCreada {
                id: Uuid::from_u128(102),
                cuenta_id,
                nombre: "Cuenta de prueba".into(),
                tipo: TipoCuenta::Efectivo,
                moneda: CodigoMoneda::VES,
                saldo_inicial: Decimal::ZERO,
                fecha_contable: None,
                timestamp,
                dispositivo_origen: "prueba".into(),
            }),
            EventoLibro::CategoriaCreada(CategoriaCreada {
                id: subcategoria_id,
                nombre: "Mercado".into(),
                tipo: TipoCategoria::Gasto,
                padre_id: Some("cat-alim".into()),
                timestamp: timestamp + chrono::Duration::seconds(1),
                dispositivo_origen: "prueba".into(),
            }),
            EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
                id: Uuid::from_u128(103),
                categoria_id: "cat-alim".into(),
                monto_limite: Decimal::from(60000),
                moneda: "VES".into(),
                umbral_porcentaje: 80,
                anio_mes: "2026-11".into(),
                timestamp: timestamp + chrono::Duration::seconds(2),
                dispositivo_origen: "prueba".into(),
            }),
            EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
                id: Uuid::from_u128(104),
                cuenta_id,
                tipo: TipoMovimiento::Gasto,
                monto: Monto::nuevo(Decimal::from(20000), CodigoMoneda::VES).unwrap(),
                categoria_id: subcategoria_id.to_string(),
                descripcion: "Compra de prueba".into(),
                fecha: NaiveDate::from_ymd_opt(2026, 11, 3).unwrap(),
                timestamp: timestamp + chrono::Duration::seconds(3),
                dispositivo_origen: "prueba".into(),
            }),
        ];

        for evento in eventos {
            repo.guardar_evento(&evento).unwrap();
        }
    }

    let respuesta = invocar_con_estado(
        "consultar_gasto_por_categoria",
        json!({
            "desde": "2026-11-01",
            "hasta": "2026-11-30",
            "cuenta_id": null
        }),
        estado,
    )
    .unwrap();

    let categorias = respuesta["categorias"].as_array().unwrap();
    let hija = categorias
        .iter()
        .find(|categoria| categoria["categoria_id"] == subcategoria_id.to_string())
        .expect("debe aparecer la subcategoría");
    assert_eq!(hija["padre_id"], "cat-alim");

    let padre = categorias
        .iter()
        .find(|categoria| categoria["categoria_id"] == "cat-alim")
        .expect("debe aparecer la categoría padre");

    let presupuesto: aplicacion::casos_de_uso::PresupuestoMesDto =
        serde_json::from_value(padre["presupuesto"].clone()).unwrap();

    assert_eq!(presupuesto.monto_limite, Decimal::from(60000));
    assert_eq!(presupuesto.gastado, Some(Decimal::from(20000)));
    assert_eq!(presupuesto.anio_mes, "2026-11");
}
