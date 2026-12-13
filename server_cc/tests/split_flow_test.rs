//! Test de Integración E2E del Flujo Canónico "The Split Flow" (Sección 2.8 del SRS).
//!
//! Valida el ciclo completo de vida social y financiera de la Entrega 6:
//! 1. Búsqueda y apretón de manos de amistades (RF-SOC-04, RF-SOC-05, INV-10).
//! 2. Validación de moneda ISO de 3 letras (RF-COM-01, función IA pi).
//! 3. Creación transaccional de grupo y membresías (RF-COM-01, RF-COM-02).
//! 4. Ofuscación 404 unificada para grupos inexistentes y no-miembros (ESC-08, RNF-07).
//! 5. Gasto 1: $100.00 en partes iguales con residuo alfabético exacto (INV-07, ESC-10, función IA pi).
//! 6. Gasto 2: Intento fallido por porcentajes al 95% y corrección al 100% (RF-COM-05, función IA pi).
//! 7. Balances exactos de grupo con suma cero certificada (INV-08, RF-COM-08).
//! 8. Resiliencia: la disolución de amistad no corrompe gastos ni balances preexistentes (RF-SOC-06).

use axum::http::StatusCode;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use server_cc::{
    db::{self, GuardarGastoParams, RolMiembro, UsuarioDb},
    division::{
        calcular_balances, calcular_partes_iguales, dividir_porcentajes, GastoParaBalance,
        ParticipanteGastoInput, ReglaDivision,
    },
    validaciones::validar_moneda_grupo,
};

fn crear_usuario(id: &str, username: &str, correo: &str, nombre: &str) -> UsuarioDb {
    UsuarioDb {
        id: id.to_string(),
        username: username.to_string(),
        nombre_visible: nombre.to_string(),
        correo_normalizado: correo.to_lowercase(),
        correo_original: correo.to_string(),
        password_hash: "argon2_demo_hash".to_string(),
        creado_en: "2026-11-10T00:00:00Z".to_string(),
    }
}

#[test]
fn test_the_split_flow_flujo_canonico_seccion_2_8() {
    let pool = db::inicializar_db(":memory:").expect("DB SQLite en memoria inicializada");

    // =========================================================================
    // PASO 1: Registro de Usuarios (Ana, Beto, Carla, Daniel)
    // =========================================================================
    let ana = crear_usuario("usr_ana", "ana", "ana@usb.ve", "Ana María");
    let beto = crear_usuario("usr_beto", "beto", "beto@usb.ve", "Alberto Gómez");
    let carla = crear_usuario("usr_carla", "carla", "carla@usb.ve", "Carla Méndez");
    let daniel = crear_usuario("usr_daniel", "daniel", "daniel@usb.ve", "Daniel Soto");

    db::insertar_usuario(&pool, &ana).expect("Ana registrada");
    db::insertar_usuario(&pool, &beto).expect("Beto registrado");
    db::insertar_usuario(&pool, &carla).expect("Carla registrada");
    db::insertar_usuario(&pool, &daniel).expect("Daniel registrado");

    // =========================================================================
    // PASO 2: Directorio Seguro y Amistades (RF-SOC-04, RF-SOC-05, INV-10)
    // =========================================================================
    // Búsqueda exacta de Beto y Carla por Ana
    let busqueda_beto = db::buscar_por_username(&pool, "beto").unwrap();
    assert_eq!(busqueda_beto.unwrap().username, "beto");

    let busqueda_carla = db::buscar_por_username(&pool, "carla").unwrap();
    assert_eq!(busqueda_carla.unwrap().username, "carla");

    // Ana invita a Beto -> Beto acepta
    let sol_beto = db::crear_invitacion_amistad(&pool, &ana.id, &beto.id).unwrap();
    db::responder_invitacion_amistad(&pool, &sol_beto.id, true).unwrap();

    // Ana invita a Carla -> Carla acepta
    let sol_carla = db::crear_invitacion_amistad(&pool, &ana.id, &carla.id).unwrap();
    db::responder_invitacion_amistad(&pool, &sol_carla.id, true).unwrap();

    // Comprobar que Ana tiene 2 amigos confirmados
    let listado_ana = db::listar_amistades_usuario(&pool, &ana.id).unwrap();
    assert_eq!(listado_ana.amigos.len(), 2);

    // =========================================================================
    // PASO 3: Validación de Moneda y Creación del Grupo (RF-COM-01)
    // =========================================================================
    // Validar moneda con la función 1 de la IA pi del lab
    assert!(validar_moneda_grupo("").is_err());
    assert_eq!(validar_moneda_grupo("USDT").unwrap(), "USDT");
    assert!(validar_moneda_grupo("123").is_err());
    let moneda_valida = validar_moneda_grupo("usd").unwrap();
    assert_eq!(moneda_valida, "USD");

    // Ana crea el grupo "Viaje a Mérida"
    let grupo = db::crear_grupo_con_admin(
        &pool,
        "Viaje a Mérida",
        Some("Vacaciones anuales entre amigos"),
        &moneda_valida,
        Some("Turismo"),
        &ana.id,
    )
    .expect("Grupo creado exitosamente");

    assert_eq!(grupo.nombre, "Viaje a Mérida");
    assert_eq!(grupo.moneda, "USD");
    assert_eq!(grupo.creado_por, ana.id);

    // =========================================================================
    // PASO 4: Membresías y Ofuscación 404 (ESC-08, RNF-07, RF-COM-02)
    // =========================================================================
    // Daniel (usuario ajeno no invitado) consulta el grupo -> 404 Not Found unificado
    let err_daniel = db::verificar_miembro_activo(&pool, &grupo.id, &daniel.id).unwrap_err();
    assert_eq!(err_daniel.estado, StatusCode::NOT_FOUND);
    assert_eq!(err_daniel.cuerpo.mensaje, "Grupo no encontrado");

    // Ana (admin) invita a Beto y Carla
    db::invitar_miembro_a_grupo(&pool, &grupo.id, &beto.id).unwrap();
    db::invitar_miembro_a_grupo(&pool, &grupo.id, &carla.id).unwrap();

    // Antes de aceptar, Beto está PENDIENTE -> debe recibir 404 Not Found (ESC-08)
    let err_beto_pendiente = db::verificar_miembro_activo(&pool, &grupo.id, &beto.id).unwrap_err();
    assert_eq!(err_beto_pendiente.estado, StatusCode::NOT_FOUND);

    // Beto y Carla aceptan la invitación
    db::responder_invitacion_grupo(&pool, &grupo.id, &beto.id, true).unwrap();
    db::responder_invitacion_grupo(&pool, &grupo.id, &carla.id, true).unwrap();

    // Ahora ambos son miembros activos
    assert_eq!(
        db::verificar_miembro_activo(&pool, &grupo.id, &beto.id).unwrap(),
        RolMiembro::Miembro
    );
    assert_eq!(
        db::verificar_miembro_activo(&pool, &grupo.id, &carla.id).unwrap(),
        RolMiembro::Miembro
    );
    assert_eq!(
        db::verificar_miembro_activo(&pool, &grupo.id, &ana.id).unwrap(),
        RolMiembro::Admin
    );

    // =========================================================================
    // PASO 5: Gasto 1 - $100.00 en Partes Iguales con Residuo Determinista (INV-07)
    // =========================================================================
    // Ana paga 100.00 USD en la "Cena de bienvenida"
    let partes_input = vec![
        (beto.id.clone(), beto.username.clone()),
        (carla.id.clone(), carla.username.clone()),
        (ana.id.clone(), ana.username.clone()),
    ];

    let cuotas_gasto_1 = calcular_partes_iguales(dec!(100.00), partes_input).unwrap();
    assert_eq!(cuotas_gasto_1.len(), 3);

    // Comprobar orden alfabético estricto de username: ana < beto < carla
    assert_eq!(cuotas_gasto_1[0].username, "ana");
    assert_eq!(cuotas_gasto_1[0].monto, dec!(33.34));
    assert!(cuotas_gasto_1[0].incluye_redondeo); // Recibe el centésimo sobrante

    assert_eq!(cuotas_gasto_1[1].username, "beto");
    assert_eq!(cuotas_gasto_1[1].monto, dec!(33.33));
    assert!(!cuotas_gasto_1[1].incluye_redondeo);

    assert_eq!(cuotas_gasto_1[2].username, "carla");
    assert_eq!(cuotas_gasto_1[2].monto, dec!(33.33));
    assert!(!cuotas_gasto_1[2].incluye_redondeo);

    // Suma exacta certificada
    let suma_cuotas_1: Decimal = cuotas_gasto_1.iter().map(|c| c.monto).sum();
    assert_eq!(suma_cuotas_1, dec!(100.00));

    // Persistir atómicamente en SQLite
    let gasto_1 = db::insertar_gasto_con_divisiones(
        &pool,
        GuardarGastoParams {
            grupo_id: &grupo.id,
            concepto: "Cena de bienvenida",
            monto: dec!(100.00),
            fecha: "2026-11-10",
            pagado_por: &ana.id,
            regla: ReglaDivision::PartesIguales,
            cuotas: &cuotas_gasto_1,
        },
    )
    .expect("Gasto 1 guardado atómicamente");

    assert_eq!(gasto_1.concepto, "Cena de bienvenida");
    assert_eq!(gasto_1.monto, dec!(100.00));

    // =========================================================================
    // PASO 6: Gasto 2 - $60.00 por Porcentajes (RF-COM-05, INV-07)
    // =========================================================================
    // Beto paga 60.00 USD por "Transporte rústico"
    // Intento inválido: porcentajes suman 95% (ana 50%, beto 25%, carla 20%) -> DEBE FALLAR
    let pcts_invalidos = vec![
        ParticipanteGastoInput {
            usuario_id: ana.id.clone(),
            username: ana.username.clone(),
            valor: Some(dec!(50.00)),
        },
        ParticipanteGastoInput {
            usuario_id: beto.id.clone(),
            username: beto.username.clone(),
            valor: Some(dec!(25.00)),
        },
        ParticipanteGastoInput {
            usuario_id: carla.id.clone(),
            username: carla.username.clone(),
            valor: Some(dec!(20.00)),
        },
    ];

    let err_pct = dividir_porcentajes(dec!(60.00), pcts_invalidos).unwrap_err();
    assert_eq!(err_pct, "Los porcentajes suman 95; faltan 5");

    // Intento válido: porcentajes suman exactamente 100.00% (ana 50%, beto 25%, carla 25%)
    let pcts_validos = vec![
        ParticipanteGastoInput {
            usuario_id: ana.id.clone(),
            username: ana.username.clone(),
            valor: Some(dec!(50.00)),
        },
        ParticipanteGastoInput {
            usuario_id: beto.id.clone(),
            username: beto.username.clone(),
            valor: Some(dec!(25.00)),
        },
        ParticipanteGastoInput {
            usuario_id: carla.id.clone(),
            username: carla.username.clone(),
            valor: Some(dec!(25.00)),
        },
    ];

    let cuotas_gasto_2 = dividir_porcentajes(dec!(60.00), pcts_validos.clone()).unwrap();
    assert_eq!(cuotas_gasto_2.len(), 3);

    // Ana: 50% de 60 = 30.00
    let cuota_ana_g2 = cuotas_gasto_2.iter().find(|c| c.username == "ana").unwrap();
    assert_eq!(cuota_ana_g2.monto, dec!(30.00));
    assert_eq!(cuota_ana_g2.porcentaje, Some(dec!(50.00)));
    assert!(!cuota_ana_g2.incluye_redondeo);

    // Beto: 25% de 60 = 15.00
    let cuota_beto_g2 = cuotas_gasto_2
        .iter()
        .find(|c| c.username == "beto")
        .unwrap();
    assert_eq!(cuota_beto_g2.monto, dec!(15.00));
    assert_eq!(cuota_beto_g2.porcentaje, Some(dec!(25.00)));

    // Carla: 25% de 60 = 15.00
    let cuota_carla_g2 = cuotas_gasto_2
        .iter()
        .find(|c| c.username == "carla")
        .unwrap();
    assert_eq!(cuota_carla_g2.monto, dec!(15.00));
    assert_eq!(cuota_carla_g2.porcentaje, Some(dec!(25.00)));

    // Persistir atómicamente en SQLite
    let gasto_2 = db::insertar_gasto_con_divisiones(
        &pool,
        GuardarGastoParams {
            grupo_id: &grupo.id,
            concepto: "Transporte rústico",
            monto: dec!(60.00),
            fecha: "2026-11-10",
            pagado_por: &beto.id,
            regla: ReglaDivision::Porcentajes,
            cuotas: &cuotas_gasto_2,
        },
    )
    .expect("Gasto 2 guardado atómicamente");

    assert_eq!(gasto_2.concepto, "Transporte rústico");
    assert_eq!(gasto_2.monto, dec!(60.00));
    // Verificar que gasto_2.divisiones también retorne los porcentajes
    for div in &gasto_2.divisiones {
        assert!(
            div.porcentaje.is_some(),
            "Las divisiones por porcentaje deben retornar el porcentaje asignado"
        );
    }

    // =========================================================================
    // PASO 7: Balances de Grupo e Invariante de Suma Cero (INV-08, RF-COM-08)
    // =========================================================================
    let miembros_grupo = vec![
        (ana.id.clone(), ana.username.clone()),
        (beto.id.clone(), beto.username.clone()),
        (carla.id.clone(), carla.username.clone()),
    ];

    let gastos_balance = vec![
        GastoParaBalance {
            pagado_por: ana.id.clone(),
            monto: dec!(100.00),
            cuotas: cuotas_gasto_1
                .iter()
                .map(|c| (c.usuario_id.clone(), c.monto))
                .collect(),
        },
        GastoParaBalance {
            pagado_por: beto.id.clone(),
            monto: dec!(60.00),
            cuotas: cuotas_gasto_2
                .iter()
                .map(|c| (c.usuario_id.clone(), c.monto))
                .collect(),
        },
    ];

    let balances =
        calcular_balances(&miembros_grupo, &gastos_balance).expect("Balances calculados");

    // Ana: pagó 100.00, le corresponde (33.34 + 30.00 = 63.34) -> Balance = +36.66
    let bal_ana = balances.iter().find(|b| b.username == "ana").unwrap();
    assert_eq!(bal_ana.pagado, dec!(100.00));
    assert_eq!(bal_ana.le_corresponde, dec!(63.34));
    assert_eq!(bal_ana.balance, dec!(36.66));

    // Beto: pagó 60.00, le corresponde (33.33 + 15.00 = 48.33) -> Balance = +11.67
    let bal_beto = balances.iter().find(|b| b.username == "beto").unwrap();
    assert_eq!(bal_beto.pagado, dec!(60.00));
    assert_eq!(bal_beto.le_corresponde, dec!(48.33));
    assert_eq!(bal_beto.balance, dec!(11.67));

    // Carla: pagó 0.00, le corresponde (33.33 + 15.00 = 48.33) -> Balance = -48.33
    let bal_carla = balances.iter().find(|b| b.username == "carla").unwrap();
    assert_eq!(bal_carla.pagado, dec!(0.00));
    assert_eq!(bal_carla.le_corresponde, dec!(48.33));
    assert_eq!(bal_carla.balance, dec!(-48.33));

    // Invariante INV-08: Suma estricta de balances == 0.00
    let suma_balances: Decimal = balances.iter().map(|b| b.balance).sum();
    assert_eq!(suma_balances, dec!(0.00));

    // =========================================================================
    // PASO 8: Resiliencia de Amistad (RF-SOC-06)
    // =========================================================================
    // Carla elimina la amistad con Ana
    db::eliminar_amistad_fisica(&pool, &sol_carla.id).expect("Amistad eliminada");

    // Comprobar que en el grupo, los gastos, cuotas y balances siguen 100% íntegros
    let grupo_recuperado = db::obtener_detalle_grupo_con_balances(&pool, &grupo.id).unwrap();
    assert_eq!(grupo_recuperado.gastos.len(), 2);
    assert_eq!(grupo_recuperado.miembros.len(), 3);
    assert_eq!(grupo_recuperado.balances.len(), 3);

    let bal_carla_post = grupo_recuperado
        .balances
        .iter()
        .find(|b| b.username == "carla")
        .unwrap();
    assert_eq!(bal_carla_post.balance, dec!(-48.33));
}
