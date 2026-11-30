use chrono::{NaiveDate, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use dominio::categoria::{catalogo_categorias_base, Categoria};
use dominio::cuenta::{calcular_saldo_cuenta, Cuenta, TipoCuenta};
use dominio::errores::ErrorDominio;
use dominio::evento::{EventoLibro, MovimientoCorregido, MovimientoRegistrado};
use dominio::moneda::CodigoMoneda;
use dominio::monto::Monto;
use dominio::movimiento::{Movimiento, TipoMovimiento};

/// INV-04 (Inmutabilidad): Verificar que el registro original permanece inalterado
/// al crearse un evento MovimientoCorregido. No se modifica ni se elimina.
#[test]
fn test_inv_04_inmutabilidad_movimiento_original() {
    let cuenta_id = Uuid::new_v4();
    let mov_id = Uuid::new_v4();
    let monto_original = Monto::nuevo(Decimal::new(50000, 2), CodigoMoneda::USD).unwrap(); // $500.00
    let fecha_original = NaiveDate::from_ymd_opt(2026, 10, 15).unwrap();
    let timestamp_original = Utc::now();

    // 1. Instanciamos el movimiento original en memoria
    let movimiento_original = Movimiento::nuevo(
        mov_id,
        cuenta_id,
        TipoMovimiento::Gasto,
        monto_original,
        "cat-alim".to_string(),
        "Almuerzo corporativo".to_string(),
        fecha_original,
        timestamp_original,
    )
    .expect("El movimiento original debe ser válido");

    // Copia de los datos originales para verificación de inalterabilidad
    let copia_id = movimiento_original.id;
    let copia_monto = movimiento_original.monto_original;
    let copia_monto_vigente = movimiento_original.monto_vigente;
    let copia_categoria = movimiento_original.categoria_id.clone();
    let copia_descripcion = movimiento_original.descripcion.clone();
    let copia_fecha = movimiento_original.fecha;
    let copia_timestamp = movimiento_original.timestamp;
    let copia_corregido = movimiento_original.corregido;

    // 2. Creamos la corrección a $50.00 USD
    let nuevo_monto = Monto::nuevo(Decimal::new(5000, 2), CodigoMoneda::USD).unwrap(); // $50.00
    let evento_correccion = movimiento_original
        .crear_evento_correccion(
            Uuid::new_v4(),
            nuevo_monto,
            Some("cat-alim".to_string()),
            Some("Almuerzo corregido".to_string()),
            None,
            Utc::now(),
            "dispositivo-test".to_string(),
        )
        .expect("La corrección debe generarse correctamente");

    // 3. Verificamos que el evento de corrección apunta al original mediante id
    assert_eq!(evento_correccion.movimiento_original_id, mov_id);
    assert_eq!(
        evento_correccion.monto_ajuste.cantidad,
        Decimal::new(45000, 2), // Delta contable +$450.00
        "El ajuste diferencial debe ser +450.00 USD"
    );

    // 4. Verificamos que el struct original permaneció 100% inalterado (Inmutabilidad INV-04)
    assert_eq!(movimiento_original.id, copia_id);
    assert_eq!(movimiento_original.monto_original, copia_monto);
    assert_eq!(movimiento_original.monto_vigente, copia_monto_vigente);
    assert_eq!(movimiento_original.categoria_id, copia_categoria);
    assert_eq!(movimiento_original.descripcion, copia_descripcion);
    assert_eq!(movimiento_original.fecha, copia_fecha);
    assert_eq!(movimiento_original.timestamp, copia_timestamp);
    assert_eq!(movimiento_original.corregido, copia_corregido);
}

/// INV-05 (Fórmula de Saldo): Verificar que el saldo de una cuenta es exactamente
/// la suma algebraica de sus ingresos menos gastos más ajustes de corrección.
#[test]
fn test_inv_05_formula_saldo_algebraica() {
    let cuenta_id = Uuid::new_v4();
    let saldo_inicial = Decimal::new(200000, 2); // $2,000.00 USD
    let moneda = CodigoMoneda::USD;

    let mut eventos = Vec::new();

    // Ingreso 1: +$500.00
    let id_ingreso1 = Uuid::new_v4();
    eventos.push(EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: id_ingreso1,
        cuenta_id,
        tipo: TipoMovimiento::Ingreso,
        monto: Monto::nuevo(Decimal::new(50000, 2), moneda).unwrap(),
        categoria_id: "cat-salario".to_string(),
        descripcion: "Pago quincena".to_string(),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(),
        timestamp: Utc::now(),
        dispositivo_origen: "test".to_string(),
    }));

    // Gasto 1: -$300.00
    let id_gasto1 = Uuid::new_v4();
    eventos.push(EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: id_gasto1,
        cuenta_id,
        tipo: TipoMovimiento::Gasto,
        monto: Monto::nuevo(Decimal::new(30000, 2), moneda).unwrap(),
        categoria_id: "cat-serv".to_string(),
        descripcion: "Internet".to_string(),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 2).unwrap(),
        timestamp: Utc::now(),
        dispositivo_origen: "test".to_string(),
    }));

    // Gasto 2: -$150.00
    let id_gasto2 = Uuid::new_v4();
    eventos.push(EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: id_gasto2,
        cuenta_id,
        tipo: TipoMovimiento::Gasto,
        monto: Monto::nuevo(Decimal::new(15000, 2), moneda).unwrap(),
        categoria_id: "cat-trans".to_string(),
        descripcion: "Combustible".to_string(),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 3).unwrap(),
        timestamp: Utc::now(),
        dispositivo_origen: "test".to_string(),
    }));

    // Corrección de Gasto 1: se anotó $300 pero eran $100 -> delta = +$200.00
    eventos.push(EventoLibro::MovimientoCorregido(MovimientoCorregido {
        id: Uuid::new_v4(),
        cuenta_id,
        movimiento_original_id: id_gasto1,
        monto_ajuste: Monto::nuevo(Decimal::new(20000, 2), moneda).unwrap(),
        nuevo_monto_vigente: Monto::nuevo(Decimal::new(10000, 2), moneda).unwrap(),
        nueva_categoria_id: None,
        nueva_descripcion: None,
        nueva_fecha: None,
        timestamp: Utc::now(),
        dispositivo_origen: "test".to_string(),
    }));

    // Corrección de Ingreso 1: se anotó $500 pero eran $600 -> delta = +$100.00
    eventos.push(EventoLibro::MovimientoCorregido(MovimientoCorregido {
        id: Uuid::new_v4(),
        cuenta_id,
        movimiento_original_id: id_ingreso1,
        monto_ajuste: Monto::nuevo(Decimal::new(10000, 2), moneda).unwrap(),
        nuevo_monto_vigente: Monto::nuevo(Decimal::new(60000, 2), moneda).unwrap(),
        nueva_categoria_id: None,
        nueva_descripcion: None,
        nueva_fecha: None,
        timestamp: Utc::now(),
        dispositivo_origen: "test".to_string(),
    }));

    // Cálculo esperado:
    // Saldo inicial: 2000
    // Ingresos: +500
    // Gastos: -300 - 150 = -450
    // Ajustes: +200 + 100 = +300
    // Saldo final = 2000 + 500 - 450 + 300 = 2350.00
    let saldo_calculado =
        calcular_saldo_cuenta(cuenta_id, saldo_inicial, moneda, &eventos).unwrap();
    assert_eq!(
        saldo_calculado,
        Decimal::new(235000, 2),
        "El saldo según INV-05 debe ser exactamente 2350.00 USD"
    );
}

/// Prueba del Flujo USD (Sección 2.2 Enunciado):
/// Simular una cuenta con saldo inicial de $1,000 USD, registrar un gasto de $500 USD,
/// registrar ingreso de $200 USD, aplicar corrección del gasto a $50 USD y validar que el
/// saldo final es exactamente $1,150.00 USD.
#[test]
fn test_prueba_flujo_usd_seccion_2_2() {
    let cuenta_id = Uuid::new_v4();
    let moneda = CodigoMoneda::USD;

    // Paso 1: Saldo inicial $1,000.00 USD
    let saldo_inicial = Decimal::new(100000, 2); // 1000.00
    let cuenta = Cuenta::nueva(
        cuenta_id,
        "Billetera dólares".to_string(),
        TipoCuenta::Efectivo,
        moneda,
        saldo_inicial,
    )
    .expect("Creación de cuenta válida");

    let mut eventos = Vec::new();

    // Paso 2: Registrar un gasto de $500 USD (Alimentación)
    let gasto_id = Uuid::new_v4();
    let gasto_monto = Monto::nuevo(Decimal::new(50000, 2), moneda).unwrap();
    eventos.push(EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: gasto_id,
        cuenta_id,
        tipo: TipoMovimiento::Gasto,
        monto: gasto_monto,
        categoria_id: "cat-alim".to_string(),
        descripcion: "Supermercado".to_string(),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 10).unwrap(),
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-alejandro".to_string(),
    }));

    // Validar saldo intermedio tras gasto: $1,000 - $500 = $500
    let saldo_tras_gasto = cuenta.calcular_saldo(&eventos).unwrap();
    assert_eq!(saldo_tras_gasto, Decimal::new(50000, 2));

    // Paso 3: Registrar ingreso de $200 USD
    let ingreso_id = Uuid::new_v4();
    let ingreso_monto = Monto::nuevo(Decimal::new(20000, 2), moneda).unwrap();
    eventos.push(EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: ingreso_id,
        cuenta_id,
        tipo: TipoMovimiento::Ingreso,
        monto: ingreso_monto,
        categoria_id: "cat-salario".to_string(),
        descripcion: "Honorarios".to_string(),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 11).unwrap(),
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-alejandro".to_string(),
    }));

    // Validar saldo intermedio tras ingreso: $500 + $200 = $700
    let saldo_tras_ingreso = cuenta.calcular_saldo(&eventos).unwrap();
    assert_eq!(saldo_tras_ingreso, Decimal::new(70000, 2));

    // Paso 4: Aplicar corrección del gasto a $50 USD
    // El gasto original era de $500.00. El nuevo valor es $50.00.
    // El ajuste diferencial es: +$450.00 a favor de la cuenta.
    let nuevo_monto_gasto = Monto::nuevo(Decimal::new(5000, 2), moneda).unwrap();
    let delta_ajuste =
        Movimiento::calcular_ajuste(TipoMovimiento::Gasto, gasto_monto, nuevo_monto_gasto)
            .expect("Cálculo de delta");
    assert_eq!(
        delta_ajuste.cantidad,
        Decimal::new(45000, 2),
        "El ajuste diferencial debe ser +$450.00"
    );

    let correccion_id = Uuid::new_v4();
    eventos.push(EventoLibro::MovimientoCorregido(MovimientoCorregido {
        id: correccion_id,
        cuenta_id,
        movimiento_original_id: gasto_id,
        monto_ajuste: delta_ajuste,
        nuevo_monto_vigente: nuevo_monto_gasto,
        nueva_categoria_id: None,
        nueva_descripcion: Some("Supermercado (monto real $50)".to_string()),
        nueva_fecha: None,
        timestamp: Utc::now(),
        dispositivo_origen: "desktop-alejandro".to_string(),
    }));

    // Validar saldo final exacto según Sección 2.2:
    // Saldo final = 1,000.00 + 200.00 - 500.00 + 450.00 = 1,150.00 USD
    let saldo_final = cuenta.calcular_saldo(&eventos).unwrap();
    assert_eq!(
        saldo_final,
        Decimal::new(115000, 2),
        "El saldo final debe ser exactamente $1,150.00 USD"
    );

    // Validar la composición detallada (Sección 2.3)
    let desglose = cuenta.calcular_composicion(&eventos).unwrap();
    assert_eq!(desglose.saldo_inicial, Decimal::new(100000, 2));
    assert_eq!(desglose.total_ingresos, Decimal::new(20000, 2));
    assert_eq!(desglose.total_gastos, Decimal::new(50000, 2));
    assert_eq!(desglose.total_ajustes, Decimal::new(45000, 2));
    assert_eq!(desglose.saldo_actual, Decimal::new(115000, 2));
}

/// Aritmética Decimal Exacta (INV-03 v2.0):
/// Rechazo de tipos de coma flotante en montos y verificación de precisión a 2 decimales.
#[test]
fn test_inv_03_aritmetica_decimal_exacta() {
    let moneda = CodigoMoneda::USD;

    // 1. Verificación de precisión: 0.10 + 0.20 == 0.30 sin distorsión de IEEE 754
    let m1 = Monto::nuevo(Decimal::new(10, 2), moneda).unwrap(); // 0.10
    let m2 = Monto::nuevo(Decimal::new(20, 2), moneda).unwrap(); // 0.20
    let suma = m1.sumar(&m2).unwrap();
    assert_eq!(suma.cantidad, Decimal::new(30, 2)); // Exactamente 0.30

    // 2. Rechazo de más de 2 decimales (ejemplo del SRS: 10.555 USD es inválido)
    let exceso_decimales = Decimal::new(10555, 3);
    let error_monto = Monto::nuevo(exceso_decimales, moneda);
    assert!(
        error_monto.is_err(),
        "Debe rechazar montos con más decimales de los permitidos por la moneda"
    );

    // 3. Rechazo de monto cero al registrar movimiento (RF-LIB-03)
    let monto_cero = Monto::nuevo(Decimal::ZERO, moneda).unwrap();
    let res_cero = Movimiento::nuevo(
        Uuid::new_v4(),
        Uuid::new_v4(),
        TipoMovimiento::Gasto,
        monto_cero,
        "cat-alim".to_string(),
        "Sin costo".to_string(),
        NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
        Utc::now(),
    );
    assert!(matches!(
        res_cero,
        Err(ErrorDominio::MontoInvalido { campo: "monto", .. })
    ));

    // 4. Rechazo de monto negativo al registrar movimiento (RF-LIB-03)
    let monto_negativo = Monto::nuevo(Decimal::new(-5000, 2), moneda).unwrap();
    let res_negativo = Movimiento::nuevo(
        Uuid::new_v4(),
        Uuid::new_v4(),
        TipoMovimiento::Ingreso,
        monto_negativo,
        "cat-salario".to_string(),
        "Negativo".to_string(),
        NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
        Utc::now(),
    );
    assert!(matches!(
        res_negativo,
        Err(ErrorDominio::MontoInvalido { campo: "monto", .. })
    ));
}

/// Catálogo Base Inmutable de Categorías:
/// Verificar que están presentes las 11 categorías oficiales del SRS y que son inmutables.
#[test]
fn test_catalogo_base_categorias_inmutables() {
    let base = catalogo_categorias_base();
    assert_eq!(
        base.len(),
        11,
        "Deben existir exactamente 11 categorías base"
    );

    let ids_esperados = [
        "cat-alim",
        "cat-trans",
        "cat-viv",
        "cat-serv",
        "cat-salud",
        "cat-educ",
        "cat-entre",
        "cat-ropa",
        "cat-salario",
        "cat-inv",
        "cat-otros",
    ];

    for id in ids_esperados {
        let cat = base.iter().find(|c| c.id == id);
        assert!(cat.is_some(), "Falta categoría base: {}", id);
        let c = cat.unwrap();
        assert!(
            !c.es_personalizada,
            "La categoría base {} no debe ser personalizada",
            id
        );
        assert!(
            c.es_base(),
            "La categoría base {} debe retornar true en es_base()",
            id
        );
        assert!(
            c.validar_eliminacion().is_err(),
            "Una categoría base no puede ser eliminada"
        );
        assert!(
            c.validar_modificacion().is_err(),
            "Una categoría base no puede ser modificada"
        );
    }

    // Una categoría personalizada sí puede modificarse o eliminarse
    let personalizada = Categoria::nueva_personalizada(
        "cat-user-1".to_string(),
        "Gimnasio".to_string(),
        dominio::categoria::TipoCategoria::Gasto,
    );
    assert!(personalizada.es_personalizada);
    assert!(!personalizada.es_base());
    assert!(personalizada.validar_eliminacion().is_ok());
    assert!(personalizada.validar_modificacion().is_ok());
}
