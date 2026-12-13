use aplicacion::errores::ErrorAplicacion;
use aplicacion::puertos::{RepositorioLibro, RepositorioSincronizacion, TransporteSincronizacion};
use chrono::{Duration, NaiveDate, Utc};
use dominio::{
    CategoriaArchivada, CategoriaCreada, CategoriaEliminada, CategoriaRenombrada, CodigoMoneda,
    CuentaCreada, EventoLibro, GastoDeGrupoAplicado, MonedaBaseCambiada, MonedaCreada, Monto,
    MovimientoCorregido, MovimientoRegistrado, PresupuestoDefinido, PresupuestoQuitado,
    TasaEliminada, TasaRegistrada, TipoCategoria, TipoCuenta, TipoMovimiento,
};
use infraestructura::{RepositorioEnMemoria, RepositorioSqlite, TransporteEnMemoria};
use rust_decimal::Decimal;
use std::collections::HashSet;
use std::fs;
use uuid::Uuid;

fn construir_los_14_eventos() -> Vec<EventoLibro> {
    let base_ts = Utc::now();
    let cuenta_id = Uuid::new_v4();
    let mov_id = Uuid::new_v4();
    let cat_id = Uuid::new_v4();
    let tasa_id = Uuid::new_v4();

    vec![
        EventoLibro::CuentaCreada(CuentaCreada {
            id: Uuid::new_v4(),
            cuenta_id,
            nombre: "Banesco USD".into(),
            tipo: TipoCuenta::Banco,
            moneda: CodigoMoneda::USD,
            saldo_inicial: Decimal::new(100000, 2),
            fecha_contable: None,
            timestamp: base_ts,
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
            id: mov_id,
            cuenta_id,
            tipo: TipoMovimiento::Gasto,
            monto: Monto::nuevo(Decimal::new(50000, 2), CodigoMoneda::USD).unwrap(),
            categoria_id: "cat-alim".into(),
            descripcion: "Cena en restaurante".into(),
            fecha: NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
            timestamp: base_ts + Duration::seconds(1),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::MovimientoCorregido(MovimientoCorregido {
            id: Uuid::new_v4(),
            cuenta_id,
            movimiento_original_id: mov_id,
            monto_ajuste: Monto::nuevo(Decimal::new(45000, 2), CodigoMoneda::USD).unwrap(),
            nuevo_monto_vigente: Monto::nuevo(Decimal::new(5000, 2), CodigoMoneda::USD).unwrap(),
            nueva_categoria_id: None,
            nueva_descripcion: Some("Cena corregida".into()),
            nueva_fecha: None,
            timestamp: base_ts + Duration::seconds(2),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: cat_id,
            nombre: "Mascotas".into(),
            tipo: TipoCategoria::Gasto,
            padre_id: None,
            timestamp: base_ts + Duration::seconds(3),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::CategoriaRenombrada(CategoriaRenombrada {
            id: Uuid::new_v4(),
            categoria_id: cat_id.to_string(),
            nuevo_nombre: "Mascotas y Veterinaria".into(),
            timestamp: base_ts + Duration::seconds(4),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::CategoriaArchivada(CategoriaArchivada {
            id: Uuid::new_v4(),
            categoria_id: cat_id.to_string(),
            timestamp: base_ts + Duration::seconds(5),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::CategoriaEliminada(CategoriaEliminada {
            id: Uuid::new_v4(),
            categoria_id: Uuid::new_v4().to_string(),
            timestamp: base_ts + Duration::seconds(6),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
            id: Uuid::new_v4(),
            categoria_id: "cat-alim".into(),
            monto_limite: Decimal::new(40000, 2),
            moneda: "USD".into(),
            umbral_porcentaje: 80,
            anio_mes: "2026-10".into(),
            timestamp: base_ts + Duration::seconds(7),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::PresupuestoQuitado(PresupuestoQuitado {
            id: Uuid::new_v4(),
            categoria_id: "cat-alim".into(),
            anio_mes: "2026-11".into(),
            timestamp: base_ts + Duration::seconds(8),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::TasaRegistrada(TasaRegistrada {
            id: tasa_id,
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: Decimal::new(88700, 2),
            fecha: NaiveDate::from_ymd_opt(2026, 10, 20).unwrap(),
            fuente: "BCV".into(),
            timestamp: base_ts + Duration::seconds(9),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::TasaEliminada(TasaEliminada {
            id: Uuid::new_v4(),
            tasa_id,
            timestamp: base_ts + Duration::seconds(10),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::MonedaCreada(MonedaCreada {
            id: Uuid::new_v4(),
            codigo: "BTC".into(),
            nombre: "Bitcoin".into(),
            simbolo: "₿".into(),
            decimales: 8,
            timestamp: base_ts + Duration::seconds(11),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::MonedaBaseCambiada(MonedaBaseCambiada {
            id: Uuid::new_v4(),
            nueva_moneda_base: "VES".into(),
            timestamp: base_ts + Duration::seconds(12),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
        EventoLibro::GastoDeGrupoAplicado(GastoDeGrupoAplicado {
            id: Uuid::new_v4(),
            evento_servidor_id: "srv-evt-14".into(),
            grupo_id: "grp-1".into(),
            gasto_id: "gst-1".into(),
            cuenta_id,
            monto: Monto::nuevo(Decimal::new(2500, 2), CodigoMoneda::USD).unwrap(),
            descripcion: "Viaje compartido".into(),
            fecha: NaiveDate::from_ymd_opt(2026, 10, 21).unwrap(),
            incluye_redondeo: false,
            categoria_id: Some("cat-otros".into()),
            timestamp: base_ts + Duration::seconds(13),
            dispositivo_origen: "desktop-alejandro".into(),
        }),
    ]
}

#[test]
fn test_persistencia_todos_los_tipos_de_eventos() {
    let mut repo = RepositorioSqlite::abrir_en_memoria().expect("SQLite en memoria");
    let los_14 = construir_los_14_eventos();
    assert_eq!(los_14.len(), 14);

    for ev in &los_14 {
        repo.guardar_evento(ev)
            .expect("Debe persistir las 14 variantes de EventoLibro");
    }

    let recuperados = repo.listar_eventos().expect("Listar 14 eventos");
    assert_eq!(recuperados.len(), 14);
    let tipos: HashSet<&'static str> = recuperados.iter().map(|e| e.tipo_str()).collect();
    assert_eq!(tipos.len(), 14);
    for (esperado, actual) in los_14.iter().zip(recuperados.iter()) {
        assert_eq!(esperado, actual);
    }
}

#[test]
fn test_inmutabilidad_triggers_completos_y_colision_en_guardar_evento() {
    let ruta_temp = std::env::temp_dir().join(format!(
        "cuentas_claras_inmutabilidad_{}.db",
        Uuid::new_v4()
    ));
    let eventos = construir_los_14_eventos();
    let cuenta = &eventos[0];
    let tasa = &eventos[9];

    {
        let mut repo = RepositorioSqlite::abrir_en_archivo(&ruta_temp).expect("Abrir SQLite");
        repo.guardar_evento(cuenta).unwrap();
        repo.guardar_evento(tasa).unwrap();

        // Colisión de identidad: mismo UUID pero distinto contenido debe fallar
        let mut colision = cuenta.clone();
        if let EventoLibro::CuentaCreada(ref mut c) = colision {
            c.nombre = "Nombre Alterado".into();
        }
        let err_col = repo
            .guardar_evento(&colision)
            .expect_err("Debe rechazar colisión de identidad");
        assert!(matches!(err_col, ErrorAplicacion::Validacion { .. }));
    }

    // Triggers SQLite deben rechazar UPDATE y DELETE sobre cualquier tipo de evento
    let conn = rusqlite::Connection::open(&ruta_temp).expect("Abrir conexión directa");
    let fk: i64 = conn
        .query_row("PRAGMA foreign_keys;", [], |r| r.get(0))
        .unwrap_or(0);
    // foreign_keys es por conexión, pero los triggers viven en el esquema de archivo:
    let _ = fk;
    let res_update = conn.execute(
        "UPDATE eventos_libro SET dispositivo_origen = 'hacked' WHERE id = ?1;",
        rusqlite::params![cuenta.id().to_string()],
    );
    assert!(res_update.is_err(), "UPDATE en eventos_libro debe abortar");

    let res_delete = conn.execute(
        "DELETE FROM eventos_libro WHERE id = ?1;",
        rusqlite::params![tasa.id().to_string()],
    );
    assert!(res_delete.is_err(), "DELETE en eventos_libro debe abortar");

    drop(conn);
    let _ = fs::remove_file(&ruta_temp);
}

#[test]
fn test_contrato_dual_sqlite_y_memoria_en_sincronizacion_y_transporte() {
    fn ejecutar_contrato<R: RepositorioSincronizacion>(repo: &mut R) {
        let cuenta_id = Uuid::new_v4();
        let cuota = GastoDeGrupoAplicado {
            id: Uuid::new_v4(),
            evento_servidor_id: "srv-1".into(),
            grupo_id: "grp-1".into(),
            gasto_id: "gst-1".into(),
            cuenta_id,
            monto: Monto::nuevo(Decimal::new(1500, 2), CodigoMoneda::USD).unwrap(),
            descripcion: "Almuerzo".into(),
            fecha: NaiveDate::from_ymd_opt(2026, 11, 1).unwrap(),
            incluye_redondeo: false,
            categoria_id: Some("cat-otros".into()),
            timestamp: Utc::now(),
            dispositivo_origen: "dev-a".into(),
        };

        // Preexistencia previa en eventos_libro (ej. importado por P2P) se reconcilia sin fallar UNIQUE
        repo.guardar_evento(&EventoLibro::GastoDeGrupoAplicado(cuota.clone()))
            .expect("Pre-guardar evento en libro");

        let mut cuota_con_espacios = cuota.clone();
        cuota_con_espacios.evento_servidor_id = "  srv-1  ".into();
        let n = repo
            .guardar_lote_con_cursor("  user-1 ", 0, 5, &[cuota_con_espacios])
            .expect("Debe reconciliar eventos_libro existente con sync_aplicados");
        assert_eq!(n, 0);
        assert_eq!(repo.obtener_cursor("user-1").unwrap(), 5);
        assert!(repo
            .eventos_servidor_aplicados("  user-1")
            .unwrap()
            .contains("srv-1"));
    }

    let mut sqlite = RepositorioSqlite::abrir_en_memoria().unwrap();
    let mut mem = RepositorioEnMemoria::nuevo();
    ejecutar_contrato(&mut sqlite);
    ejecutar_contrato(&mut mem);

    // Contrato TransporteEnMemoria con normalización .bin y rechazo de traversal
    let t = TransporteEnMemoria::nuevo("dev-1");
    t.escribir_lote("lote_001.bin", b"hola").unwrap();
    assert_eq!(t.leer_lote("dev-1", "lote_001").unwrap(), b"hola");
    assert_eq!(
        t.listar_lotes_dispositivo("dev-1").unwrap(),
        vec!["lote_001"]
    );
    assert!(t.escribir_lote("../malo", b"x").is_err());
    assert!(t.leer_lote("../otro", "lote_001").is_err());
}

#[test]
fn test_idempotencia_inv_13_eventos_duplicados_no_fallan_ni_duplican() {
    let mut repo = RepositorioSqlite::abrir_en_memoria().expect("SQLite en memoria");
    let evento_id = Uuid::new_v4();
    let cuenta_id = Uuid::new_v4();

    let evento = EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: evento_id,
        cuenta_id,
        tipo: TipoMovimiento::Ingreso,
        monto: Monto::nuevo(Decimal::new(20000, 2), CodigoMoneda::USD).unwrap(),
        categoria_id: "cat-salario".into(),
        descripcion: "Pago de honorarios".into(),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 16).unwrap(),
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });

    // Guardar por primera vez
    repo.guardar_evento(&evento)
        .expect("Primer guardado exitoso");

    // Guardar por segunda vez (mismo ID -> debe aplicar ON CONFLICT DO NOTHING)
    repo.guardar_evento(&evento)
        .expect("Segundo guardado idempotente");

    let eventos = repo.listar_eventos().expect("Listar eventos");
    assert_eq!(
        eventos.len(),
        1,
        "El evento duplicado no debe insertarse dos veces"
    );
    assert_eq!(eventos[0].id(), evento_id);
}

#[test]
fn test_inmutabilidad_inv_04_coexistencia_de_original_y_correccion() {
    let mut repo = RepositorioSqlite::abrir_en_memoria().expect("SQLite en memoria");
    let cuenta_id = Uuid::new_v4();
    let original_id = Uuid::new_v4();

    let gasto_original = EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: original_id,
        cuenta_id,
        tipo: TipoMovimiento::Gasto,
        monto: Monto::nuevo(Decimal::new(50000, 2), CodigoMoneda::USD).unwrap(),
        categoria_id: "cat-alim".into(),
        descripcion: "Gasto original de $500".into(),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 17).unwrap(),
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });
    repo.guardar_evento(&gasto_original).unwrap();

    let correccion = EventoLibro::MovimientoCorregido(MovimientoCorregido {
        id: Uuid::new_v4(),
        cuenta_id,
        movimiento_original_id: original_id,
        monto_ajuste: Monto::nuevo(Decimal::new(45000, 2), CodigoMoneda::USD).unwrap(),
        nuevo_monto_vigente: Monto::nuevo(Decimal::new(5000, 2), CodigoMoneda::USD).unwrap(),
        nueva_categoria_id: None,
        nueva_descripcion: None,
        nueva_fecha: None,
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });
    repo.guardar_evento(&correccion).unwrap();

    let eventos = repo.listar_eventos().unwrap();
    assert_eq!(eventos.len(), 2);
    // El original no fue modificado ni eliminado
    if let EventoLibro::MovimientoRegistrado(orig) = &eventos[0] {
        assert_eq!(orig.id, original_id);
        assert_eq!(orig.monto.cantidad, Decimal::new(50000, 2));
    } else {
        panic!("El primer evento debe ser el movimiento original inalterado");
    }
}

#[test]
fn test_persistencia_local_archivo_sqlite_inv_16_rnf_01() {
    let ruta_temp = std::env::temp_dir().join(format!("cuentas_claras_test_{}.db", Uuid::new_v4()));

    // Bloque 1: Crear y escribir en el archivo SQLite
    {
        let mut repo =
            RepositorioSqlite::abrir_en_archivo(&ruta_temp).expect("Abrir archivo SQLite");
        let evento = EventoLibro::CategoriaCreada(CategoriaCreada {
            id: Uuid::new_v4(),
            nombre: "Categoría Local Dispositivo".into(),
            tipo: TipoCategoria::Gasto,
            padre_id: None,
            timestamp: Utc::now(),
            dispositivo_origen: "desktop-offline".into(),
        });
        repo.guardar_evento(&evento).expect("Guardar en archivo");
    }

    // Bloque 2: Reabrir el archivo y comprobar que persiste sin red ni servidor
    {
        let repo_reabierto =
            RepositorioSqlite::abrir_en_archivo(&ruta_temp).expect("Reabrir archivo");
        let eventos = repo_reabierto.listar_eventos().expect("Listar desde disco");
        assert_eq!(eventos.len(), 1);
        if let EventoLibro::CategoriaCreada(cat) = &eventos[0] {
            assert_eq!(cat.nombre, "Categoría Local Dispositivo");
        } else {
            panic!("El evento no coincide");
        }
    }

    // Limpieza
    let _ = fs::remove_file(ruta_temp);
}

#[test]
fn test_persistencia_tasas_y_eliminacion_inmutable() {
    let mut repo = RepositorioSqlite::abrir_en_memoria().expect("SQLite en memoria");

    let tasa_1_id = Uuid::new_v4();
    let tasa_1 = EventoLibro::TasaRegistrada(dominio::TasaRegistrada {
        id: tasa_1_id,
        moneda_origen: "USD".into(),
        moneda_destino: "VES".into(),
        valor: Decimal::new(88700, 2), // 887.00
        fecha: NaiveDate::from_ymd_opt(2026, 10, 20).unwrap(),
        fuente: "BCV".into(),
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });

    let tasa_2_id = Uuid::new_v4();
    let tasa_2 = EventoLibro::TasaRegistrada(dominio::TasaRegistrada {
        id: tasa_2_id,
        moneda_origen: "USDT".into(),
        moneda_destino: "VES".into(),
        valor: Decimal::new(100000, 2), // 1000.00
        fecha: NaiveDate::from_ymd_opt(2026, 10, 21).unwrap(),
        fuente: "casa de cambio".into(),
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });

    // 1. Guardar ambas tasas
    repo.guardar_evento(&tasa_1).expect("Guardar tasa 1");
    repo.guardar_evento(&tasa_2).expect("Guardar tasa 2");

    // Idempotencia: guardar tasa 1 de nuevo no duplica ni falla (INV-13)
    repo.guardar_evento(&tasa_1)
        .expect("Guardar duplicado tasa 1");

    let activas = repo.listar_tasas_activas().expect("Listar tasas activas");
    assert_eq!(activas.len(), 2);

    // 2. Eliminar tasa 1 por error mediante evento inmutable TasaEliminada (sin DELETE)
    let eliminacion_id = Uuid::new_v4();
    let evento_elim = EventoLibro::TasaEliminada(dominio::TasaEliminada {
        id: eliminacion_id,
        tasa_id: tasa_1_id,
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });
    repo.guardar_evento(&evento_elim)
        .expect("Guardar evento TasaEliminada");

    // Comprobar que en la base de datos están los 3 eventos físicos (inmutabilidad estricta INV-04/INV-13)
    let todos_los_eventos = repo.listar_eventos().expect("Listar todos los eventos");
    assert_eq!(todos_los_eventos.len(), 3);
    assert_eq!(todos_los_eventos[0].tipo_str(), "TasaRegistrada");
    assert_eq!(todos_los_eventos[1].tipo_str(), "TasaRegistrada");
    assert_eq!(todos_los_eventos[2].tipo_str(), "TasaEliminada");

    // Comprobar que la proyección activa ahora solo contiene tasa 2 (USDT/VES)
    let activas_despues = repo
        .listar_tasas_activas()
        .expect("Listar tasas activas tras eliminacion");
    assert_eq!(activas_despues.len(), 1);
    assert_eq!(activas_despues[0].id, tasa_2_id);
    assert_eq!(activas_despues[0].moneda_origen, "USDT");
}

#[test]
fn test_persistencia_monedas_personalizadas_y_solo_insert() {
    let mut repo = RepositorioSqlite::abrir_en_memoria().expect("SQLite en memoria");

    let moneda_btc_id = Uuid::new_v4();
    let evento_btc = EventoLibro::MonedaCreada(dominio::MonedaCreada {
        id: moneda_btc_id,
        codigo: "BTC".into(),
        nombre: "Bitcoin".into(),
        simbolo: "₿".into(),
        decimales: 8,
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });

    let moneda_cop_id = Uuid::new_v4();
    let evento_cop = EventoLibro::MonedaCreada(dominio::MonedaCreada {
        id: moneda_cop_id,
        codigo: "COP".into(),
        nombre: "Peso Colombiano".into(),
        simbolo: "$".into(),
        decimales: 2,
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });

    // 1. Guardar eventos de creación de moneda
    repo.guardar_evento(&evento_btc)
        .expect("Guardar moneda BTC");
    repo.guardar_evento(&evento_cop)
        .expect("Guardar moneda COP");

    // 2. Idempotencia: re-insertar mismo evento con mismo ID no debe fallar ni duplicar (INV-13)
    repo.guardar_evento(&evento_btc)
        .expect("Guardar duplicado BTC");

    let eventos = repo.listar_eventos().expect("Listar todos los eventos");
    assert_eq!(eventos.len(), 2);
    assert_eq!(eventos[0].tipo_str(), "MonedaCreada");
    assert_eq!(eventos[1].tipo_str(), "MonedaCreada");

    // 3. Proyeccion de monedas personalizadas
    let personalizadas = repo
        .listar_monedas_personalizadas()
        .expect("Listar monedas personalizadas");
    assert_eq!(personalizadas.len(), 2);
    assert_eq!(personalizadas[0].codigo, "BTC");
    assert_eq!(personalizadas[0].decimales, 8);
    assert_eq!(personalizadas[1].codigo, "COP");
    assert_eq!(personalizadas[1].decimales, 2);
}

#[test]
fn test_persistencia_moneda_base_cambiada_y_default_usd() {
    let mut repo = RepositorioSqlite::abrir_en_memoria().expect("SQLite en memoria");

    // 1. Por defecto, un libro sin eventos de cambio tiene moneda base USD
    let base_inicial = repo
        .obtener_moneda_base()
        .expect("Obtener moneda base por defecto");
    assert_eq!(base_inicial, "USD");

    // 2. Registrar cambio de moneda base a VES
    let evento_cambio_1 = EventoLibro::MonedaBaseCambiada(dominio::MonedaBaseCambiada {
        id: Uuid::new_v4(),
        nueva_moneda_base: "VES".into(),
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });
    repo.guardar_evento(&evento_cambio_1)
        .expect("Guardar cambio a VES");

    let base_ves = repo
        .obtener_moneda_base()
        .expect("Obtener moneda base tras cambio");
    assert_eq!(base_ves, "VES");

    // 3. Registrar nuevo cambio de moneda base a EUR
    let evento_id_eur = Uuid::new_v4();
    let evento_cambio_2 = EventoLibro::MonedaBaseCambiada(dominio::MonedaBaseCambiada {
        id: evento_id_eur,
        nueva_moneda_base: "EUR".into(),
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });
    repo.guardar_evento(&evento_cambio_2)
        .expect("Guardar cambio a EUR");

    // Idempotencia: el mismo evento con mismo ID no debe duplicar (INV-13)
    repo.guardar_evento(&evento_cambio_2)
        .expect("Guardar duplicado EUR");

    let base_eur = repo
        .obtener_moneda_base()
        .expect("Obtener moneda base tras segundo cambio");
    assert_eq!(base_eur, "EUR");

    // Comprobar que en la base de datos están los 2 eventos inmutables
    let todos = repo.listar_eventos().expect("Listar todos los eventos");
    assert_eq!(todos.len(), 2);
    assert_eq!(todos[0].tipo_str(), "MonedaBaseCambiada");
    assert_eq!(todos[1].tipo_str(), "MonedaBaseCambiada");
}
