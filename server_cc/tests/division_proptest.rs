use proptest::prelude::*;
use rust_decimal::Decimal;
use server_cc::division::{
    calcular_balances, calcular_partes_iguales, GastoParaBalance,
};

#[test]
fn test_caso_borde_un_solo_participante() {
    let participantes = vec![("id_solo".to_string(), "solo".to_string())];
    let monto = Decimal::new(10050, 2); // 100.50
    let cuotas = calcular_partes_iguales(monto, participantes).unwrap();

    assert_eq!(cuotas.len(), 1);
    assert_eq!(cuotas[0].monto, monto);
    assert!(!cuotas[0].incluye_redondeo);
}

#[test]
fn test_caso_borde_monto_minimo_un_centimo() {
    // 0.01 entre 3 personas: ana recibe 0.01 con redondeo, beto y carla 0.00
    let participantes = vec![
        ("id_beto".to_string(), "beto".to_string()),
        ("id_carla".to_string(), "carla".to_string()),
        ("id_ana".to_string(), "ana".to_string()),
    ];
    let monto = Decimal::new(1, 2); // 0.01
    let cuotas = calcular_partes_iguales(monto, participantes).unwrap();

    assert_eq!(cuotas[0].username, "ana");
    assert_eq!(cuotas[0].monto, Decimal::new(1, 2));
    assert!(cuotas[0].incluye_redondeo);

    assert_eq!(cuotas[1].username, "beto");
    assert_eq!(cuotas[1].monto, Decimal::ZERO);
    assert!(!cuotas[1].incluye_redondeo);

    assert_eq!(cuotas[2].username, "carla");
    assert_eq!(cuotas[2].monto, Decimal::ZERO);
    assert!(!cuotas[2].incluye_redondeo);

    let sum: Decimal = cuotas.iter().map(|c| c.monto).sum();
    assert_eq!(sum, monto);
}

#[test]
fn test_caso_borde_monto_grande() {
    // 1,000,000.00 entre 7 personas (número primo)
    let participantes: Vec<(String, String)> = (1..=7)
        .map(|i| (format!("id_{}", i), format!("user_{:02}", i)))
        .collect();
    let monto = Decimal::new(100000000, 2); // 1,000,000.00
    let cuotas = calcular_partes_iguales(monto, participantes).unwrap();

    let sum: Decimal = cuotas.iter().map(|c| c.monto).sum();
    assert_eq!(sum, monto);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    #[test]
    fn prop_suma_cuotas_iguales_siempre_es_exacta(
        centimos in 1i64..10_000_000i64, // desde 0.01 hasta 100,000.00
        num_participantes in 1usize..=25usize
    ) {
        let monto = Decimal::new(centimos, 2);
        let participantes: Vec<(String, String)> = (0..num_participantes)
            .map(|i| (format!("id_{}", i), format!("usuario_{:02}", (num_participantes - i))))
            .collect();

        let cuotas = calcular_partes_iguales(monto, participantes).expect("Cálculo exitoso");

        // 1. La suma de todas las cuotas calculadas debe ser exactamente igual al monto total
        let suma: Decimal = cuotas.iter().map(|c| c.monto).sum();
        prop_assert_eq!(suma, monto);

        // 2. Todos los montos deben tener a lo sumo 2 decimales
        for c in &cuotas {
            prop_assert!(c.monto.scale() <= 2);
        }

        // 3. Quienes tienen redondeo activo deben estar estrictamente al inicio por orden alfabético
        let mut paso_a_sin_redondeo = false;
        for c in &cuotas {
            if c.incluye_redondeo {
                prop_assert!(!paso_a_sin_redondeo, "Un usuario con redondeo apareció después de uno sin redondeo");
            } else {
                paso_a_sin_redondeo = true;
            }
        }
    }

    #[test]
    fn prop_balances_grupo_siempre_suman_cero(
        num_miembros in 2usize..=10usize,
        num_gastos in 1usize..=10usize,
        seed in 1u64..1000u64
    ) {
        let miembros: Vec<(String, String)> = (0..num_miembros)
            .map(|i| (format!("user_id_{}", i), format!("miembro_{}", i)))
            .collect();

        let mut gastos = Vec::new();
        for g_idx in 0..num_gastos {
            let pagador_id = format!("user_id_{}", (seed as usize + g_idx) % num_miembros);
            let centimos = ((seed * (g_idx as u64 + 1) * 37) % 50000 + 100) as i64;
            let monto = Decimal::new(centimos, 2);

            let cuotas_res = calcular_partes_iguales(monto, miembros.clone()).expect("ok");
            let cuotas_tuplas = cuotas_res.into_iter().map(|c| (c.usuario_id, c.monto)).collect();

            gastos.push(GastoParaBalance {
                pagado_por: pagador_id,
                monto,
                cuotas: cuotas_tuplas,
            });
        }

        let balances = calcular_balances(&miembros, &gastos).expect("Balances balanceados");

        // Invariante INV-08: La suma de todos los balances es exactamente 0.00
        let suma: Decimal = balances.iter().map(|b| b.balance).sum();
        prop_assert_eq!(suma, Decimal::ZERO);
    }
}
