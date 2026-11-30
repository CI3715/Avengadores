use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use dominio::errores::ErrorDominio;
use dominio::moneda::{
    catalogo_base, es_moneda_base, validar_codigo_moneda, validar_inmutabilidad_moneda_base,
    validar_moneda_propia, CodigoMoneda,
};
use dominio::monto::Monto;
use dominio::tasa::{HistorialTasas, TasaCambio};

/// Helper para crear instancias de TasaCambio en pruebas
fn crear_tasa(
    origen: &str,
    destino: &str,
    valor_str: &str,
    fecha_str: &str,
    fuente: &str,
    timestamp: DateTime<Utc>,
) -> TasaCambio {
    let valor = valor_str.parse::<Decimal>().expect("Decimal válido");
    let fecha = NaiveDate::parse_from_str(fecha_str, "%Y-%m-%d").expect("Fecha YYYY-MM-DD válida");
    TasaCambio::nueva(
        Uuid::new_v4(),
        origen,
        destino,
        valor,
        fecha,
        fuente,
        timestamp,
        None, // No se fuerza fecha actual en helper genérico
    )
    .expect("Tasa de prueba debe ser válida")
}

// =========================================================================
// 1. Rechazo de Parámetros Inválidos (RF-CAM-03)
// =========================================================================

#[test]
fn test_rechazo_tasa_valor_cero_o_negativo() {
    let fecha = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();
    let ahora = Utc::now();

    // Valor cero
    let err_cero = TasaCambio::nueva(
        Uuid::new_v4(),
        "USD",
        "VES",
        Decimal::ZERO,
        fecha,
        "BCV",
        ahora,
        Some(fecha),
    )
    .unwrap_err();

    assert_eq!(err_cero.campo(), "valor");
    assert!(
        err_cero.to_string().contains("mayor que cero"),
        "El mensaje debe indicar que el valor debe ser mayor a cero"
    );

    // Valor negativo
    let err_negativo = TasaCambio::nueva(
        Uuid::new_v4(),
        "USD",
        "VES",
        Decimal::new(-88700, 2),
        fecha,
        "BCV",
        ahora,
        Some(fecha),
    )
    .unwrap_err();

    assert_eq!(err_negativo.campo(), "valor");
}

#[test]
fn test_rechazo_tasa_fecha_futura() {
    let hoy = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();
    let fecha_futura = NaiveDate::from_ymd_opt(2026, 10, 25).unwrap();
    let ahora = Utc::now();

    let err_futura = TasaCambio::nueva(
        Uuid::new_v4(),
        "USD",
        "VES",
        Decimal::new(88700, 2),
        fecha_futura,
        "BCV",
        ahora,
        Some(hoy),
    )
    .unwrap_err();

    assert_eq!(err_futura.campo(), "fecha");
    assert!(
        err_futura
            .to_string()
            .contains("no puede superar la fecha actual"),
        "Debe rechazar fechas futuras"
    );
}

#[test]
fn test_rechazo_tasa_sin_fuente() {
    let fecha = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();
    let ahora = Utc::now();

    let err_fuente_vacia = TasaCambio::nueva(
        Uuid::new_v4(),
        "USD",
        "VES",
        Decimal::new(88700, 2),
        fecha,
        "   ",
        ahora,
        Some(fecha),
    )
    .unwrap_err();

    assert_eq!(err_fuente_vacia.campo(), "fuente");
}

#[test]
fn test_rechazo_tasa_monedas_iguales() {
    let fecha = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();
    let ahora = Utc::now();

    let err_iguales = TasaCambio::nueva(
        Uuid::new_v4(),
        "USD",
        "usd",
        Decimal::ONE,
        fecha,
        "Misma",
        ahora,
        Some(fecha),
    )
    .unwrap_err();

    assert_eq!(err_iguales.campo(), "moneda_destino");
    assert!(
        err_iguales.to_string().contains("distintas entre sí"),
        "No se puede registrar tasa entre la misma moneda"
    );
}

#[test]
fn test_rechazo_tasa_mas_de_8_decimales() {
    let fecha = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();
    let ahora = Utc::now();
    // 9 decimales
    let valor_9_dec = Decimal::new(123456789, 9);

    let err = TasaCambio::nueva(
        Uuid::new_v4(),
        "USD",
        "VES",
        valor_9_dec,
        fecha,
        "BCV",
        ahora,
        Some(fecha),
    )
    .unwrap_err();

    assert_eq!(err.campo(), "valor");
    assert!(err.to_string().contains("8 decimales"));
}

// =========================================================================
// 2. Selección de Tasa Vigente (RF-CAM-03, Decisión 1.A)
// =========================================================================

#[test]
fn test_seleccion_tasa_vigente_por_fecha_y_desempate_timestamp() {
    let t1 = DateTime::parse_from_rfc3339("2026-10-15T10:00:00Z")
        .unwrap()
        .with_timezone(&Utc);
    let t2_a = DateTime::parse_from_rfc3339("2026-10-20T08:00:00Z")
        .unwrap()
        .with_timezone(&Utc);
    let t2_b = DateTime::parse_from_rfc3339("2026-10-20T16:30:00Z")
        .unwrap()
        .with_timezone(&Utc);

    let tasa_15 = crear_tasa("USD", "VES", "850.00", "2026-10-15", "BCV Mañana", t1);
    let tasa_20_temprana = crear_tasa("USD", "VES", "880.00", "2026-10-20", "BCV Mañana", t2_a);
    let tasa_20_tarde = crear_tasa("USD", "VES", "887.00", "2026-10-20", "BCV Cierre", t2_b);

    let historial = HistorialTasas::new(vec![
        tasa_15.clone(),
        tasa_20_temprana.clone(),
        tasa_20_tarde.clone(),
    ]);

    // Caso A: Consulta al 2026-10-18 (debe usar la del 15 porque la del 20 es posterior)
    let fecha_18 = NaiveDate::from_ymd_opt(2026, 10, 18).unwrap();
    let res_18 = historial
        .obtener_tasa_vigente("USD", "VES", fecha_18)
        .expect("Tasa vigente encontrada");
    assert_eq!(res_18.valor_original, Decimal::new(85000, 2));
    assert_eq!(res_18.fecha, NaiveDate::from_ymd_opt(2026, 10, 15).unwrap());
    assert_eq!(res_18.fuente, "BCV Mañana");
    assert!(!res_18.es_inversa);

    // Caso B: Consulta al 2026-10-22 (debe usar la del 20 de timestamp posterior: 887.00)
    let fecha_22 = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap();
    let res_22 = historial
        .obtener_tasa_vigente("USD", "VES", fecha_22)
        .expect("Tasa vigente encontrada");
    assert_eq!(res_22.valor_original, Decimal::new(88700, 2));
    assert_eq!(res_22.fecha, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
    assert_eq!(res_22.fuente, "BCV Cierre");
    assert!(!res_22.es_inversa);
}

// =========================================================================
// 3. Cálculo de Inversa Exacta (Sección 2.3 Especificación)
// =========================================================================

#[test]
fn test_calculo_de_inversa_exacta_88700_ves_a_usd() {
    let _fecha_tasa = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();
    let timestamp = Utc::now();

    // Registrada: 1 USD = 887.00 VES
    let tasa_usd_ves = crear_tasa("USD", "VES", "887.00", "2026-10-20", "BCV", timestamp);
    let historial = HistorialTasas::new(vec![tasa_usd_ves]);

    // Convertir 88.700,00 VES a USD en fecha 2026-10-20 (o posterior)
    let monto_ves = Decimal::new(8870000, 2); // 88.700,00
    let fecha_consulta = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap();

    let (monto_usd, tasa_aplicada) = historial
        .convertir_monto(monto_ves, "VES", "USD", 2, fecha_consulta)
        .expect("Conversión inversa exitosa");

    // 88.700 ÷ 887 = 100,00 USD exactos
    assert_eq!(
        monto_usd,
        Decimal::new(10000, 2),
        "88.700,00 VES a USD debe resultar exactamente 100,00 USD"
    );
    assert!(tasa_aplicada.es_inversa);
    assert_eq!(tasa_aplicada.par_original, "USD/VES");
    assert_eq!(tasa_aplicada.valor_original, Decimal::new(88700, 2));
}

// =========================================================================
// 4. INV-02 y Tasa Faltante (La Regla de Oro)
// =========================================================================

#[test]
fn test_inv_02_error_tasa_faltante_sin_triangulacion() {
    let fecha = NaiveDate::from_ymd_opt(2026, 10, 23).unwrap();
    let timestamp = Utc::now();

    // Existen tasas USD->VES y USDT->VES, pero NO entre USDT y USD
    let tasa1 = crear_tasa("USD", "VES", "887.00", "2026-10-20", "BCV", timestamp);
    let tasa2 = crear_tasa("USDT", "VES", "1000.00", "2026-10-21", "Casa", timestamp);

    let historial = HistorialTasas::new(vec![tasa1, tasa2]);

    // Consultar conversión de USDT a USD (prohibido triangular a través de VES según INV-02)
    let err = historial
        .obtener_tasa_vigente("USDT", "USD", fecha)
        .unwrap_err();

    match &err {
        ErrorDominio::TasaFaltante {
            origen,
            destino,
            fecha: f,
        } => {
            assert_eq!(origen, "USDT");
            assert_eq!(destino, "USD");
            assert_eq!(*f, fecha);
            assert!(
                err.to_string().contains("Falta una tasa de USDT a USD"),
                "El mensaje de error debe nombrar con precisión el par faltante"
            );
        }
        _ => panic!("Debe emitir ErrorDominio::TasaFaltante"),
    }
}

#[test]
fn test_inv_02_error_al_sumar_distintas_monedas_sin_tasa() {
    let m1 = Monto::nuevo(Decimal::new(10000, 2), CodigoMoneda::USD).unwrap();
    let m2 = Monto::nuevo(Decimal::new(50000, 2), CodigoMoneda::VES).unwrap();

    let err = m1.sumar(&m2).unwrap_err();
    match err {
        ErrorDominio::MonedasDistintas { de, a } => {
            assert_eq!(de, "USD");
            assert_eq!(a, "VES");
        }
        _ => panic!("Debe fallar con MonedasDistintas"),
    }
}

// =========================================================================
// 5. Redondeo Final (INV-03) y Validación de Monedas Propias (RF-CAM-01)
// =========================================================================

#[test]
fn test_inv_03_redondeo_final_unico_segun_decimales_moneda_base() {
    let timestamp = Utc::now();
    // Tasa con fracción compleja: 1 USD = 3.33333333 BRL
    let tasa = crear_tasa(
        "USD",
        "BRL",
        "3.33333333",
        "2026-10-01",
        "Mercado",
        timestamp,
    );
    let historial = HistorialTasas::new(vec![tasa]);
    let fecha = NaiveDate::from_ymd_opt(2026, 10, 10).unwrap();

    // 10.00 USD * 3.33333333 = 33.3333333 -> redondeo a 2 decimales = 33.33 BRL
    let (monto_brl, _) = historial
        .convertir_monto(Decimal::new(1000, 2), "USD", "BRL", 2, fecha)
        .unwrap();
    assert_eq!(monto_brl, Decimal::new(3333, 2));

    // Moneda propia con 0 decimales (ej. CLP o JPY)
    let (monto_cero_dec, _) = historial
        .convertir_monto(Decimal::new(1000, 2), "USD", "BRL", 0, fecha)
        .unwrap();
    assert_eq!(monto_cero_dec, Decimal::new(33, 0));

    // Moneda cripto propia con 8 decimales
    let (monto_8_dec, _) = historial
        .convertir_monto(Decimal::new(1000, 2), "USD", "BRL", 8, fecha)
        .unwrap();
    assert_eq!(monto_8_dec, Decimal::new(3333333330, 8));
}

#[test]
fn test_rf_cam_01_validacion_monedas_propias_y_catalogo_inmutable() {
    // 1. Las 4 de fábrica son inmutables
    let catalogo = catalogo_base();
    assert_eq!(catalogo.len(), 4);
    assert!(es_moneda_base("VES"));
    assert!(es_moneda_base("USD"));
    assert!(es_moneda_base("EUR"));
    assert!(es_moneda_base("USDT"));
    assert!(validar_inmutabilidad_moneda_base("USD").is_err());

    // 2. Moneda propia válida (código 3-5 letras, decimales 0-8)
    let cripto = validar_moneda_propia("BTC", "Bitcoin", "₿", 8).unwrap();
    assert_eq!(cripto.codigo, "BTC");
    assert_eq!(cripto.decimales, 8);

    let fiduciaria = validar_moneda_propia("COP", "Peso Colombiano", "COL$", 2).unwrap();
    assert_eq!(fiduciaria.codigo, "COP");
    assert_eq!(fiduciaria.decimales, 2);

    let cero_dec = validar_moneda_propia("CLP", "Peso Chileno", "$", 0).unwrap();
    assert_eq!(cero_dec.decimales, 0);

    // 3. Códigos inválidos (minúsculas, números, menos de 3 o más de 5 letras)
    assert!(validar_codigo_moneda("us").is_err());
    assert!(validar_codigo_moneda("usd").is_err()); // minúsculas
    assert!(validar_codigo_moneda("TOOLONG").is_err()); // > 5
    assert!(validar_codigo_moneda("US1").is_err()); // caracteres no alfabéticos

    // 4. Decimales inválidos (> 8)
    assert!(validar_moneda_propia("TOKEN", "Super Token", "TK", 9).is_err());

    // 5. Nombre o símbolo vacíos
    assert!(validar_moneda_propia("CAD", "   ", "C$", 2).is_err());
    assert!(validar_moneda_propia("CAD", "Dólar Canadiense", "  ", 2).is_err());
}
