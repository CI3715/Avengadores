use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use server_cc::division::{
    calcular_division_con_precision, calcular_partes_iguales, dividir_porcentajes,
    ParticipanteGastoInput, ReglaDivision,
};

fn participantes(valores: [Option<Decimal>; 3]) -> Vec<ParticipanteGastoInput> {
    ["ana", "beto", "carla"]
        .into_iter()
        .zip(valores)
        .map(|(nombre, valor)| ParticipanteGastoInput {
            usuario_id: nombre.into(),
            username: nombre.into(),
            valor,
        })
        .collect()
}

#[test]
fn partes_iguales_con_ocho_decimales_conservan_total() {
    let cuotas = calcular_division_con_precision(
        dec!(1),
        ReglaDivision::PartesIguales,
        participantes([None, None, None]),
        8,
    )
    .unwrap();

    assert_eq!(cuotas[0].monto, dec!(0.33333334));
    assert_eq!(cuotas[1].monto, dec!(0.33333333));
    assert_eq!(cuotas[2].monto, dec!(0.33333333));
    assert!(cuotas[0].incluye_redondeo);
    assert_eq!(cuotas.iter().map(|c| c.monto).sum::<Decimal>(), dec!(1));
}

#[test]
fn porcentajes_con_ocho_decimales_conservan_total() {
    let cuotas = calcular_division_con_precision(
        dec!(0.00000001),
        ReglaDivision::Porcentajes,
        participantes([Some(dec!(50)), Some(dec!(25)), Some(dec!(25))]),
        8,
    )
    .unwrap();

    assert_eq!(cuotas[0].monto, dec!(0.00000001));
    assert_eq!(
        cuotas.iter().map(|c| c.monto).sum::<Decimal>(),
        dec!(0.00000001)
    );
}

#[test]
fn montos_fijos_admiten_ocho_decimales() {
    let cuotas = calcular_division_con_precision(
        dec!(0.00000006),
        ReglaDivision::MontosFijos,
        participantes([
            Some(dec!(0.00000001)),
            Some(dec!(0.00000002)),
            Some(dec!(0.00000003)),
        ]),
        8,
    )
    .unwrap();

    assert_eq!(
        cuotas.iter().map(|c| c.monto).sum::<Decimal>(),
        dec!(0.00000006)
    );
}

#[test]
fn rechaza_precision_invalida_y_decimales_excesivos() {
    for precision in [0, 1, 9, 28] {
        assert!(calcular_division_con_precision(
            dec!(1),
            ReglaDivision::PartesIguales,
            participantes([None, None, None]),
            precision,
        )
        .is_err());
    }

    assert!(calcular_division_con_precision(
        dec!(0.000000001),
        ReglaDivision::PartesIguales,
        participantes([None, None, None]),
        8,
    )
    .is_err());
}

#[test]
fn ceros_sobrantes_no_invalidan_un_monto() {
    let cuotas =
        calcular_partes_iguales(dec!(10.0000), vec![("ana".into(), "ana".into())]).unwrap();

    assert_eq!(cuotas[0].monto, dec!(10));
}

#[test]
fn porcentaje_con_desbordamiento_devuelve_error() {
    let resultado = dividir_porcentajes(
        Decimal::MAX,
        vec![ParticipanteGastoInput {
            usuario_id: "ana".into(),
            username: "ana".into(),
            valor: Some(dec!(100)),
        }],
    );
    assert!(resultado.is_err());
}
