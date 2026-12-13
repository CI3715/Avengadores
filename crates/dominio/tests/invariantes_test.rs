use rust_decimal::Decimal;
use uuid::Uuid;

use dominio::cuenta::{Cuenta, TipoCuenta};
use dominio::errores::ErrorDominio;
use dominio::moneda::CodigoMoneda;
use dominio::monto::Monto;

/// INV-01 / INV-03: Validación de escala decimal con rust_decimal.
#[test]
fn monto_decimal_scale_validation() {
    // Valido: 1.23 con 2 decimales
    let ok = Monto::nuevo(Decimal::new(123, 2), CodigoMoneda::USD);
    assert!(
        ok.is_ok(),
        "El Monto válido debe construirse con 2 decimales"
    );

    // Inválido: 1.234 con 3 decimales para moneda con 2 decimales
    let err = Monto::nuevo(Decimal::new(1234, 3), CodigoMoneda::USD);
    assert!(err.is_err());
    match err {
        Err(ErrorDominio::MontoInvalido { campo, mensaje: _ }) => {
            assert_eq!(campo, "monto");
        }
        _ => panic!("Se esperaba MontoInvalido"),
    }

    let err_cuenta = Cuenta::nueva(
        Uuid::new_v4(),
        "Cuenta".to_string(),
        TipoCuenta::Efectivo,
        CodigoMoneda::USD,
        Decimal::new(1234, 3),
    );
    assert!(matches!(
        err_cuenta,
        Err(ErrorDominio::SaldoInvalido {
            campo: "saldo_inicial",
            ..
        })
    ));
}

/// INV-02: No sumar montos de monedas distintas.
#[test]
fn sumar_distintas_monedas_error() {
    let a = Monto::nuevo(Decimal::new(10000, 2), CodigoMoneda::USD).unwrap(); // 100.00 USD
    let b = Monto::nuevo(Decimal::new(5000, 2), CodigoMoneda::VES).unwrap(); // 50.00 VES

    let res = a.sumar(&b);
    assert!(matches!(res, Err(ErrorDominio::MonedasDistintas { .. })));
}

/// INV-18: La moneda de la cuenta queda definida al crearla (no hay método para cambiarla).
#[test]
fn cuenta_moneda_immutable() {
    let id = Uuid::new_v4();
    let cuenta = Cuenta::nueva(
        id,
        "Caja".to_string(),
        TipoCuenta::Efectivo,
        CodigoMoneda::VES,
        Decimal::new(10000, 2),
    )
    .expect("debe crear la cuenta");

    // Se puede leer la moneda mediante el getter
    assert_eq!(cuenta.moneda(), CodigoMoneda::VES);

    // Desde un test de integración no hay forma de cambiar la moneda porque no se expone
    // un setter: esto refuerza INV-18 (la API pública no permite cambiar la moneda).
}
