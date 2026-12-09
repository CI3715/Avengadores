use chrono::{NaiveDate, TimeZone, Utc};
use dominio::{
    fusionar_evento, ordenar_eventos_canonicamente, CategoriaArchivada, CategoriaEliminada,
    CategoriaRenombrada, CodigoMoneda, CuentaCreada, EventoLibro, Monto, MovimientoRegistrado,
    PresupuestoDefinido, PresupuestoQuitado, ResultadoFusion, TipoCuenta, TipoMovimiento,
};
use rust_decimal::Decimal;
use std::collections::HashMap;
use uuid::Uuid;

fn crear_evento_cuenta(id: Uuid, nombre: &str, dispositivo: &str, ts_secs: i64) -> EventoLibro {
    EventoLibro::CuentaCreada(CuentaCreada {
        id,
        cuenta_id: Uuid::new_v4(),
        nombre: nombre.to_string(),
        tipo: TipoCuenta::Efectivo,
        moneda: CodigoMoneda::USD,
        saldo_inicial: Decimal::new(100, 0),
        fecha_contable: None,
        timestamp: Utc.timestamp_opt(ts_secs, 0).unwrap(),
        dispositivo_origen: dispositivo.to_string(),
    })
}

fn crear_evento_movimiento(
    id: Uuid,
    cuenta_id: Uuid,
    monto_num: i64,
    desc: &str,
    dispositivo: &str,
    ts_secs: i64,
) -> EventoLibro {
    EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id,
        cuenta_id,
        tipo: TipoMovimiento::Gasto,
        monto: Monto::nuevo(Decimal::new(monto_num, 0), CodigoMoneda::USD).unwrap(),
        categoria_id: "cat_general".to_string(),
        descripcion: desc.to_string(),
        fecha: NaiveDate::from_ymd_opt(2026, 11, 24).unwrap(),
        timestamp: Utc.timestamp_opt(ts_secs, 0).unwrap(),
        dispositivo_origen: dispositivo.to_string(),
    })
}

#[test]
fn test_fusion_evento_nuevo_es_aceptado() {
    let existentes = HashMap::new();
    let evento = crear_evento_cuenta(Uuid::new_v4(), "Efectivo USD", "laptop", 1000);

    let resultado = fusionar_evento(&existentes, evento);
    assert_eq!(resultado, ResultadoFusion::Aceptado);
}

#[test]
fn test_fusion_idempotencia_evento_identico_es_ya_existente() {
    let mut existentes = HashMap::new();
    let id = Uuid::new_v4();
    let evento1 = crear_evento_cuenta(id, "Banesco USD", "laptop", 1000);
    existentes.insert(id, evento1.clone());

    // Fusión con exactamente el mismo evento (idéntico en todos sus campos)
    let resultado = fusionar_evento(&existentes, evento1);
    assert_eq!(resultado, ResultadoFusion::YaExistente);
}

#[test]
fn test_fusion_rechazo_colision_mismo_id_contenido_distinto() {
    let mut existentes = HashMap::new();
    let id_compartido = Uuid::new_v4();
    let cuenta_id = Uuid::new_v4();

    let evento_original =
        crear_evento_movimiento(id_compartido, cuenta_id, 50, "Almuerzo", "laptop", 1500);
    existentes.insert(id_compartido, evento_original);

    // Evento entrante con el mismo ID pero con monto alterado
    let evento_alterado_monto = crear_evento_movimiento(
        id_compartido,
        cuenta_id,
        150, // Monto diferente
        "Almuerzo",
        "laptop",
        1500,
    );

    let resultado = fusionar_evento(&existentes, evento_alterado_monto);
    match resultado {
        ResultadoFusion::RechazadoColision { id, motivo } => {
            assert_eq!(id, id_compartido);
            assert!(motivo.contains("contenido distinto"));
        }
        _ => panic!(
            "Se esperaba RechazadoColision pero se obtuvo {:?}",
            resultado
        ),
    }

    // Evento entrante con el mismo ID pero con descripción alterada
    let evento_alterado_desc = crear_evento_movimiento(
        id_compartido,
        cuenta_id,
        50,
        "Cena de lujo", // Descripcion diferente
        "laptop",
        1500,
    );

    let resultado_desc = fusionar_evento(&existentes, evento_alterado_desc);
    match resultado_desc {
        ResultadoFusion::RechazadoColision { id, .. } => {
            assert_eq!(id, id_compartido);
        }
        _ => panic!("Se esperaba RechazadoColision por cambio de descripción"),
    }
}

#[test]
fn test_orden_canonico_determinista_por_timestamp_dispositivo_e_id() {
    let uuid_a = Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap();
    let uuid_b = Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap();
    let uuid_c = Uuid::parse_str("00000000-0000-0000-0000-000000000003").unwrap();
    let uuid_d = Uuid::parse_str("00000000-0000-0000-0000-000000000004").unwrap();

    // 1. Diferente timestamp
    let e1 = crear_evento_cuenta(uuid_a, "Cuenta 1", "laptop", 100);
    let e2 = crear_evento_cuenta(uuid_b, "Cuenta 2", "laptop", 200);

    // 2. Mismo timestamp (200), diferente dispositivo ("laptop" vs "telefono")
    let e3 = crear_evento_cuenta(uuid_c, "Cuenta 3", "telefono", 200);

    // 3. Mismo timestamp (200), mismo dispositivo ("laptop"), diferente id (uuid_b vs uuid_d)
    let e4 = crear_evento_cuenta(uuid_d, "Cuenta 4", "laptop", 200);

    // Arreglo en orden intencionalmente desordenado
    let mut eventos = vec![e3.clone(), e2.clone(), e1.clone(), e4.clone()];
    ordenar_eventos_canonicamente(&mut eventos);

    // Secuencia canónica esperada:
    // 1º e1: ts 100
    // 2º e2: ts 200, "laptop", uuid_b (termina en 2)
    // 3º e4: ts 200, "laptop", uuid_d (termina en 4)
    // 4º e3: ts 200, "telefono" (lexicográficamente "telefono" > "laptop")
    assert_eq!(eventos[0].id(), uuid_a);
    assert_eq!(eventos[1].id(), uuid_b);
    assert_eq!(eventos[2].id(), uuid_d);
    assert_eq!(eventos[3].id(), uuid_c);
}

#[test]
fn test_convergencia_independiente_del_orden_de_arribo() {
    let id1 = Uuid::new_v4();
    let id2 = Uuid::new_v4();
    let id3 = Uuid::new_v4();

    let ev1 = crear_evento_cuenta(id1, "C1", "dispositivo_a", 10);
    let ev2 = crear_evento_cuenta(id2, "C2", "dispositivo_b", 20);
    let ev3 = crear_evento_cuenta(id3, "C3", "dispositivo_a", 30);

    // Instancia 1 recibe en orden 1, 2, 3
    let mut lista_instancia_1 = vec![ev1.clone(), ev2.clone(), ev3.clone()];
    // Instancia 2 recibe en orden inverso 3, 1, 2
    let mut lista_instancia_2 = vec![ev3.clone(), ev1.clone(), ev2.clone()];

    ordenar_eventos_canonicamente(&mut lista_instancia_1);
    ordenar_eventos_canonicamente(&mut lista_instancia_2);

    assert_eq!(lista_instancia_1, lista_instancia_2);
}

#[test]
fn test_fusion_nuevos_eventos_entrega_9_orden_canonico_y_colisiones() {
    let ts = Utc.timestamp_opt(1_700_000_000, 0).unwrap();
    let id1 = Uuid::parse_str("00000000-0000-0000-0000-000000000010").unwrap();
    let id2 = Uuid::parse_str("00000000-0000-0000-0000-000000000020").unwrap();
    let id3 = Uuid::parse_str("00000000-0000-0000-0000-000000000030").unwrap();
    let id4 = Uuid::parse_str("00000000-0000-0000-0000-000000000040").unwrap();
    let id5 = Uuid::parse_str("00000000-0000-0000-0000-000000000050").unwrap();

    let ev_ren = EventoLibro::CategoriaRenombrada(CategoriaRenombrada {
        id: id1,
        categoria_id: "cat-1".into(),
        nuevo_nombre: "Mercado Fresco".into(),
        timestamp: ts,
        dispositivo_origen: "disp-a".into(),
    });
    let ev_arch = EventoLibro::CategoriaArchivada(CategoriaArchivada {
        id: id2,
        categoria_id: "cat-1".into(),
        timestamp: ts,
        dispositivo_origen: "disp-a".into(),
    });
    let ev_elim = EventoLibro::CategoriaEliminada(CategoriaEliminada {
        id: id3,
        categoria_id: "cat-2".into(),
        timestamp: ts,
        dispositivo_origen: "disp-b".into(),
    });
    let ev_pres_def = EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
        id: id4,
        categoria_id: "cat-alim".into(),
        monto_limite: Decimal::new(6000000, 2),
        moneda: "VES".into(),
        umbral_porcentaje: 80,
        anio_mes: "2026-11".into(),
        timestamp: ts + chrono::Duration::seconds(5),
        dispositivo_origen: "disp-a".into(),
    });
    let ev_pres_quit = EventoLibro::PresupuestoQuitado(PresupuestoQuitado {
        id: id5,
        categoria_id: "cat-alim".into(),
        anio_mes: "2026-12".into(),
        timestamp: ts + chrono::Duration::seconds(10),
        dispositivo_origen: "disp-a".into(),
    });

    // Ordenamiento canónico determinista
    let mut eventos = vec![
        ev_pres_quit.clone(),
        ev_elim.clone(),
        ev_pres_def.clone(),
        ev_arch.clone(),
        ev_ren.clone(),
    ];
    ordenar_eventos_canonicamente(&mut eventos);
    assert_eq!(eventos[0].id(), id1);
    assert_eq!(eventos[1].id(), id2);
    assert_eq!(eventos[2].id(), id3);
    assert_eq!(eventos[3].id(), id4);
    assert_eq!(eventos[4].id(), id5);

    // Idempotencia y detección de colisión para PresupuestoDefinido
    let mut existentes = HashMap::new();
    existentes.insert(id4, ev_pres_def.clone());
    assert_eq!(
        fusionar_evento(&existentes, ev_pres_def),
        ResultadoFusion::YaExistente
    );

    let ev_pres_alterado = EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
        id: id4,
        categoria_id: "cat-alim".into(),
        monto_limite: Decimal::new(9000000, 2),
        moneda: "VES".into(),
        umbral_porcentaje: 80,
        anio_mes: "2026-11".into(),
        timestamp: ts + chrono::Duration::seconds(5),
        dispositivo_origen: "disp-a".into(),
    });
    assert!(matches!(
        fusionar_evento(&existentes, ev_pres_alterado),
        ResultadoFusion::RechazadoColision { id, .. } if id == id4
    ));
}
