use aplicacion::casos_de_uso::ConsultarPatrimonioUseCase;
use aplicacion::puertos::RepositorioLibro;
use chrono::NaiveDate;
use dominio::{CodigoMoneda, CuentaCreada, EventoLibro, TipoCuenta};
use infraestructura::RepositorioSqlite;
use rust_decimal::Decimal;
use uuid::Uuid;

#[test]
fn test_the_exchange_flow_seccion_2_3() {
    let mut repo = RepositorioSqlite::abrir_en_memoria().expect("SQLite en memoria");
    let fecha = NaiveDate::from_ymd_opt(2026, 10, 26).unwrap();
    let timestamp = fecha.and_hms_opt(12, 0, 0).unwrap().and_utc();

    // 1. Cuentas: 88.700 VES, 200 USD, 50 USDT
    repo.guardar_evento(&EventoLibro::CuentaCreada(CuentaCreada {
        id: Uuid::new_v4(),
        cuenta_id: Uuid::new_v4(),
        nombre: "Cuenta Mercantil VES".into(),
        tipo: TipoCuenta::Banco,
        moneda: CodigoMoneda::VES,
        saldo_inicial: Decimal::new(8870000, 2),
        fecha_contable: None,
        timestamp,
        dispositivo_origen: "test".into(),
    }))
    .unwrap();

    repo.guardar_evento(&EventoLibro::CuentaCreada(CuentaCreada {
        id: Uuid::new_v4(),
        cuenta_id: Uuid::new_v4(),
        nombre: "Efectivo USD".into(),
        tipo: TipoCuenta::Efectivo,
        moneda: CodigoMoneda::USD,
        saldo_inicial: Decimal::new(20000, 2),
        fecha_contable: None,
        timestamp,
        dispositivo_origen: "test".into(),
    }))
    .unwrap();

    repo.guardar_evento(&EventoLibro::CuentaCreada(CuentaCreada {
        id: Uuid::new_v4(),
        cuenta_id: Uuid::new_v4(),
        nombre: "Binance USDT".into(),
        tipo: TipoCuenta::BilleteraDigital,
        moneda: CodigoMoneda::USDT,
        saldo_inicial: Decimal::new(5000, 2),
        fecha_contable: None,
        timestamp,
        dispositivo_origen: "test".into(),
    }))
    .unwrap();

    // 2. Base VES, tasas USD->VES = 887, USDT->VES = 1000
    repo.guardar_evento(&EventoLibro::MonedaBaseCambiada(
        dominio::MonedaBaseCambiada {
            id: Uuid::new_v4(),
            nueva_moneda_base: "VES".into(),
            timestamp,
            dispositivo_origen: "test".into(),
        },
    ))
    .unwrap();

    repo.guardar_evento(&EventoLibro::TasaRegistrada(dominio::TasaRegistrada {
        id: Uuid::new_v4(),
        moneda_origen: "USD".into(),
        moneda_destino: "VES".into(),
        valor: Decimal::new(88700, 2),
        fecha,
        fuente: "BCV".into(),
        timestamp,
        dispositivo_origen: "test".into(),
    }))
    .unwrap();

    repo.guardar_evento(&EventoLibro::TasaRegistrada(dominio::TasaRegistrada {
        id: Uuid::new_v4(),
        moneda_origen: "USDT".into(),
        moneda_destino: "VES".into(),
        valor: Decimal::new(100000, 2),
        fecha,
        fuente: "Binance".into(),
        timestamp,
        dispositivo_origen: "test".into(),
    }))
    .unwrap();

    let pat_ves = ConsultarPatrimonioUseCase::nuevo(&repo)
        .ejecutar(Some(fecha))
        .unwrap();
    assert_eq!(pat_ves.moneda_base, "VES");
    assert_eq!(pat_ves.total_consolidado, Some(Decimal::new(31610000, 2))); // 316.100,00 VES
    assert!(pat_ves.tasa_faltante_aviso.is_none());

    // 3. Cambiar base a USD: se usa inversa de VES (100 USD), detecta tasa faltante USDT->USD
    repo.guardar_evento(&EventoLibro::MonedaBaseCambiada(
        dominio::MonedaBaseCambiada {
            id: Uuid::new_v4(),
            nueva_moneda_base: "USD".into(),
            timestamp: timestamp + chrono::Duration::seconds(1),
            dispositivo_origen: "test".into(),
        },
    ))
    .unwrap();

    let pat_usd_incompleto = ConsultarPatrimonioUseCase::nuevo(&repo)
        .ejecutar(Some(fecha))
        .unwrap();
    assert_eq!(pat_usd_incompleto.moneda_base, "USD");
    assert!(pat_usd_incompleto.total_consolidado.is_none());
    assert!(pat_usd_incompleto.tasa_faltante_aviso.is_some());
    assert!(pat_usd_incompleto
        .tasa_faltante_aviso
        .unwrap()
        .contains("USDT"));

    // 4. Registrar 1 USDT = 1 USD -> Total pasa a 350,00 USD
    repo.guardar_evento(&EventoLibro::TasaRegistrada(dominio::TasaRegistrada {
        id: Uuid::new_v4(),
        moneda_origen: "USDT".into(),
        moneda_destino: "USD".into(),
        valor: Decimal::new(100, 2), // 1.00
        fecha,
        fuente: "Paridad".into(),
        timestamp: timestamp + chrono::Duration::seconds(2),
        dispositivo_origen: "test".into(),
    }))
    .unwrap();

    let pat_usd_completo = ConsultarPatrimonioUseCase::nuevo(&repo)
        .ejecutar(Some(fecha))
        .unwrap();
    assert_eq!(pat_usd_completo.moneda_base, "USD");
    assert_eq!(
        pat_usd_completo.total_consolidado,
        Some(Decimal::new(35000, 2))
    ); // 350,00 USD
    assert!(pat_usd_completo.tasa_faltante_aviso.is_none());
}
