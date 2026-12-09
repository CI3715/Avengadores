use aplicacion::puertos::RepositorioLibro;
use chrono::{NaiveDate, Utc};
use dominio::{
    CategoriaCreada, CodigoMoneda, CuentaCreada, EventoLibro, Monto, MovimientoCorregido,
    MovimientoRegistrado, TipoCategoria, TipoCuenta, TipoMovimiento,
};
use infraestructura::RepositorioSqlite;
use rust_decimal::Decimal;
use std::fs;
use uuid::Uuid;

#[test]
fn test_persistencia_todos_los_tipos_de_eventos() {
    let mut repo = RepositorioSqlite::abrir_en_memoria().expect("SQLite en memoria");
    let cuenta_id = Uuid::new_v4();

    // 1. CuentaCreada
    let evento_cuenta = EventoLibro::CuentaCreada(CuentaCreada {
        id: Uuid::new_v4(),
        cuenta_id,
        nombre: "Banesco USD".into(),
        tipo: TipoCuenta::Banco,
        moneda: CodigoMoneda::USD,
        saldo_inicial: Decimal::new(100000, 2), // $1000.00
        fecha_contable: None,
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });
    repo.guardar_evento(&evento_cuenta).expect("Guardar cuenta");

    // 2. MovimientoRegistrado (Gasto de $500.00)
    let mov_id = Uuid::new_v4();
    let evento_gasto = EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: mov_id,
        cuenta_id,
        tipo: TipoMovimiento::Gasto,
        monto: Monto::nuevo(Decimal::new(50000, 2), CodigoMoneda::USD).unwrap(),
        categoria_id: "cat-alim".into(),
        descripcion: "Cena en restaurante".into(),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });
    repo.guardar_evento(&evento_gasto).expect("Guardar gasto");

    // 3. MovimientoCorregido (Ajuste de $500 a $50 -> Delta +$450.00)
    let evento_correccion = EventoLibro::MovimientoCorregido(MovimientoCorregido {
        id: Uuid::new_v4(),
        cuenta_id,
        movimiento_original_id: mov_id,
        monto_ajuste: Monto::nuevo(Decimal::new(45000, 2), CodigoMoneda::USD).unwrap(),
        nuevo_monto_vigente: Monto::nuevo(Decimal::new(5000, 2), CodigoMoneda::USD).unwrap(),
        nueva_categoria_id: None,
        nueva_descripcion: Some("Cena almuerzo ejecutivo corregido".into()),
        nueva_fecha: None,
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });
    repo.guardar_evento(&evento_correccion)
        .expect("Guardar corrección");

    // 4. CategoriaCreada
    let evento_cat = EventoLibro::CategoriaCreada(CategoriaCreada {
        id: Uuid::new_v4(),
        nombre: "Mascotas y Veterinaria".into(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-stefano".into(),
    });
    repo.guardar_evento(&evento_cat).expect("Guardar categoría");

    // Verificar que los 4 eventos están presentes
    let eventos = repo.listar_eventos().expect("Listar eventos");
    assert_eq!(eventos.len(), 4);
    assert_eq!(eventos[0].tipo_str(), "CuentaCreada");
    assert_eq!(eventos[1].tipo_str(), "MovimientoRegistrado");
    assert_eq!(eventos[2].tipo_str(), "MovimientoCorregido");
    assert_eq!(eventos[3].tipo_str(), "CategoriaCreada");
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
