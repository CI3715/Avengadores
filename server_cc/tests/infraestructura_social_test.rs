use rust_decimal_macros::dec;
use server_cc::{
    db::{self, GuardarGastoParams, RolMiembro, UsuarioDb},
    division::{CuotaParticipante, ReglaDivision},
};

fn crear_usuario(id: &str, username: &str, correo: &str) -> UsuarioDb {
    UsuarioDb {
        id: id.to_string(),
        username: username.to_string(),
        nombre_visible: format!("Nombre {}", username),
        correo_normalizado: correo.to_lowercase(),
        correo_original: correo.to_string(),
        password_hash: "hash_demo".to_string(),
        creado_en: "2026-11-09T00:00:00Z".to_string(),
    }
}

#[test]
fn test_ofuscacion_404_verificar_miembro_activo() {
    let pool = db::inicializar_db(":memory:").expect("DB inicializada");

    // Creamos 3 usuarios: ana (creadora/admin), beto (invitado pendiente), carla (ajena)
    let ana = crear_usuario("u_ana", "ana", "ana@usb.ve");
    let beto = crear_usuario("u_beto", "beto", "beto@usb.ve");
    let carla = crear_usuario("u_carla", "carla", "carla@usb.ve");

    db::insertar_usuario(&pool, &ana).unwrap();
    db::insertar_usuario(&pool, &beto).unwrap();
    db::insertar_usuario(&pool, &carla).unwrap();

    // 1. Grupo inexistente -> debe responder 404 Not Found (ESC-08)
    let err_inexistente =
        db::verificar_miembro_activo(&pool, "grupo_fantasma", &ana.id).unwrap_err();
    assert_eq!(err_inexistente.estado, axum::http::StatusCode::NOT_FOUND);
    assert_eq!(err_inexistente.cuerpo.mensaje, "Grupo no encontrado");

    // 2. Crear grupo real con ana como admin
    let grupo = db::crear_grupo_con_admin(
        &pool,
        "Viaje a Mérida",
        Some("Vacaciones"),
        "USD",
        Some("Marzo"),
        &ana.id,
    )
    .unwrap();

    // 3. Usuario ajeno (carla) -> debe responder exactamente el MISMO 404 (ESC-08)
    let err_ajeno = db::verificar_miembro_activo(&pool, &grupo.id, &carla.id).unwrap_err();
    assert_eq!(err_ajeno.estado, axum::http::StatusCode::NOT_FOUND);
    assert_eq!(err_ajeno.cuerpo.mensaje, "Grupo no encontrado");

    // 4. Invitar a beto (estado PENDIENTE) -> no ve el grupo hasta aceptar, responde el MISMO 404 (RF-COM-02, ESC-08)
    db::invitar_miembro_a_grupo(&pool, &grupo.id, &beto.id).unwrap();
    let err_pendiente = db::verificar_miembro_activo(&pool, &grupo.id, &beto.id).unwrap_err();
    assert_eq!(err_pendiente.estado, axum::http::StatusCode::NOT_FOUND);
    assert_eq!(err_pendiente.cuerpo.mensaje, "Grupo no encontrado");

    // 5. Creador (ana) -> miembro activo con rol ADMIN
    let rol_ana = db::verificar_miembro_activo(&pool, &grupo.id, &ana.id).unwrap();
    assert_eq!(rol_ana, RolMiembro::Admin);

    // 6. Beto acepta la invitación -> ahora sí es miembro activo
    db::responder_invitacion_grupo(&pool, &grupo.id, &beto.id, true).unwrap();
    let rol_beto = db::verificar_miembro_activo(&pool, &grupo.id, &beto.id).unwrap();
    assert_eq!(rol_beto, RolMiembro::Miembro);
}

#[test]
fn test_transaccion_atomica_gasto_y_detalle_con_balances() {
    let pool = db::inicializar_db(":memory:").expect("DB inicializada");

    let ana = crear_usuario("u_ana", "ana", "ana@usb.ve");
    let beto = crear_usuario("u_beto", "beto", "beto@usb.ve");
    let carla = crear_usuario("u_carla", "carla", "carla@usb.ve");

    db::insertar_usuario(&pool, &ana).unwrap();
    db::insertar_usuario(&pool, &beto).unwrap();
    db::insertar_usuario(&pool, &carla).unwrap();

    let grupo = db::crear_grupo_con_admin(&pool, "Viaje", None, "USD", None, &ana.id).unwrap();

    // Invitar y aceptar a beto y carla
    db::invitar_miembro_a_grupo(&pool, &grupo.id, &beto.id).unwrap();
    db::responder_invitacion_grupo(&pool, &grupo.id, &beto.id, true).unwrap();

    db::invitar_miembro_a_grupo(&pool, &grupo.id, &carla.id).unwrap();
    db::responder_invitacion_grupo(&pool, &grupo.id, &carla.id, true).unwrap();

    // Insertar gasto de 100.00 pagado por ana entre los tres
    let cuotas = vec![
        CuotaParticipante {
            usuario_id: ana.id.clone(),
            username: ana.username.clone(),
            monto: dec!(33.34),
            porcentaje: None,
            incluye_redondeo: true,
        },
        CuotaParticipante {
            usuario_id: beto.id.clone(),
            username: beto.username.clone(),
            monto: dec!(33.33),
            porcentaje: None,
            incluye_redondeo: false,
        },
        CuotaParticipante {
            usuario_id: carla.id.clone(),
            username: carla.username.clone(),
            monto: dec!(33.33),
            porcentaje: None,
            incluye_redondeo: false,
        },
    ];

    let gasto_dto = db::insertar_gasto_con_divisiones(
        &pool,
        GuardarGastoParams {
            grupo_id: &grupo.id,
            concepto: "Almuerzo Mérida",
            monto: dec!(100.00),
            fecha: "2026-11-09",
            pagado_por: &ana.id,
            regla: ReglaDivision::PartesIguales,
            cuotas: &cuotas,
        },
    )
    .unwrap();

    assert_eq!(gasto_dto.monto, dec!(100.00));
    assert_eq!(gasto_dto.divisiones.len(), 3);

    // Consultar detalle y balance del grupo
    let detalle = db::obtener_detalle_grupo_con_balances(&pool, &grupo.id).unwrap();
    assert_eq!(detalle.miembros.len(), 3);
    assert_eq!(detalle.gastos.len(), 1);

    // Balances
    let b_ana = detalle
        .balances
        .iter()
        .find(|b| b.username == "ana")
        .unwrap();
    assert_eq!(b_ana.pagado, dec!(100.00));
    assert_eq!(b_ana.le_corresponde, dec!(33.34));
    assert_eq!(b_ana.balance, dec!(66.66));

    let b_beto = detalle
        .balances
        .iter()
        .find(|b| b.username == "beto")
        .unwrap();
    assert_eq!(b_beto.pagado, dec!(0.00));
    assert_eq!(b_beto.le_corresponde, dec!(33.33));
    assert_eq!(b_beto.balance, dec!(-33.33));

    let b_carla = detalle
        .balances
        .iter()
        .find(|b| b.username == "carla")
        .unwrap();
    assert_eq!(b_carla.pagado, dec!(0.00));
    assert_eq!(b_carla.le_corresponde, dec!(33.33));
    assert_eq!(b_carla.balance, dec!(-33.33));

    // Suma de balances = exactamente 0.00 (INV-08)
    let suma_balances: rust_decimal::Decimal = detalle.balances.iter().map(|b| b.balance).sum();
    assert_eq!(suma_balances, dec!(0.00));

    // Verificar emisión atómica de eventos en usuario_cambios (ADR-15, Entrega 7)
    let (cambios_ana, cursor_ana, mas_ana) =
        db::consultar_cambios_usuario(&pool, &ana.id, 0, 10).unwrap();
    assert_eq!(cambios_ana.len(), 1);
    assert_eq!(cursor_ana, 1);
    assert!(!mas_ana);
    assert_eq!(cambios_ana[0].posicion, 1);
    assert_eq!(cambios_ana[0].nombre_grupo, "Viaje");
    assert_eq!(cambios_ana[0].concepto, "Almuerzo Mérida");
    assert_eq!(cambios_ana[0].monto, dec!(33.34));
    assert!(cambios_ana[0].incluye_redondeo);

    let (cambios_beto, cursor_beto, mas_beto) =
        db::consultar_cambios_usuario(&pool, &beto.id, 0, 10).unwrap();
    assert_eq!(cambios_beto.len(), 1);
    assert_eq!(cursor_beto, 1);
    assert!(!mas_beto);
    assert_eq!(cambios_beto[0].monto, dec!(33.33));
    assert!(!cambios_beto[0].incluye_redondeo);
}

#[test]
fn test_amistades_ciclo_completo_y_busqueda() {
    let pool = db::inicializar_db(":memory:").expect("DB inicializada");

    let ana = crear_usuario("u_ana", "ana", "ana@usb.ve");
    let beto = crear_usuario("u_beto", "beto", "beto@usb.ve");

    db::insertar_usuario(&pool, &ana).unwrap();
    db::insertar_usuario(&pool, &beto).unwrap();

    // Búsqueda exacta de usuario sin correo
    let perfil = db::buscar_perfil_publico_por_username(&pool, "ana")
        .unwrap()
        .unwrap();
    assert_eq!(perfil.username, "ana");
    assert_eq!(perfil.nombre_visible, "Nombre ana");

    // Búsqueda de inexistente
    let no_existe = db::buscar_perfil_publico_por_username(&pool, "anita").unwrap();
    assert!(no_existe.is_none());

    // Crear invitación
    let invitacion = db::crear_invitacion_amistad(&pool, &ana.id, &beto.id).unwrap();
    assert_eq!(invitacion.estado, "PENDIENTE");

    // Verificar estado bidireccional
    let estado = db::consultar_estado_amistad(&pool, &beto.id, &ana.id).unwrap();
    assert!(estado.is_some());
    assert_eq!(estado.unwrap().1, "PENDIENTE");

    // No son amigos confirmados todavía
    assert!(!db::son_amigos_confirmados(&pool, &ana.id, &beto.id).unwrap());

    // Responder (Aceptar)
    let aceptada = db::responder_invitacion_amistad(&pool, &invitacion.id, true).unwrap();
    assert_eq!(aceptada.estado, "ACEPTADA");

    // Ahora son amigos confirmados
    assert!(db::son_amigos_confirmados(&pool, &ana.id, &beto.id).unwrap());

    // Eliminar amistad
    db::eliminar_amistad_fisica(&pool, &invitacion.id).unwrap();
    assert!(!db::son_amigos_confirmados(&pool, &ana.id, &beto.id).unwrap());
}

fn preparar_prueba_idempotencia() -> (db::DbPool, String, Vec<CuotaParticipante>) {
    let pool = db::inicializar_db(":memory:").unwrap();
    let ana = crear_usuario("u_ana", "ana", "ana@usb.ve");
    db::insertar_usuario(&pool, &ana).unwrap();

    let grupo = db::crear_grupo_con_admin(&pool, "Prueba", None, "USD", None, &ana.id).unwrap();

    let cuotas = vec![CuotaParticipante {
        usuario_id: ana.id,
        username: ana.username,
        monto: dec!(10),
        porcentaje: None,
        incluye_redondeo: false,
    }];

    (pool, grupo.id, cuotas)
}

#[test]
fn idempotencia_concurrente_crea_un_solo_gasto() {
    use std::sync::{Arc, Barrier};

    let (pool, grupo_id, cuotas) = preparar_prueba_idempotencia();
    let barrera = Arc::new(Barrier::new(2));
    let mut hilos = Vec::new();

    for _ in 0..2 {
        let pool = pool.clone();
        let grupo_id = grupo_id.clone();
        let cuotas = cuotas.clone();
        let barrera = barrera.clone();

        hilos.push(std::thread::spawn(move || {
            let ruta = format!("/grupos/{grupo_id}/gastos");
            barrera.wait();

            db::insertar_gasto_idempotente(
                &pool,
                GuardarGastoParams {
                    grupo_id: &grupo_id,
                    concepto: "Compra",
                    monto: dec!(10),
                    fecha: "2026-12-13",
                    pagado_por: "u_ana",
                    regla: ReglaDivision::PartesIguales,
                    cuotas: &cuotas,
                },
                Some(("clave-prueba", "u_ana", &ruta, "hash-prueba")),
            )
            .unwrap()
        }));
    }

    let respuestas: Vec<_> = hilos.into_iter().map(|h| h.join().unwrap()).collect();

    assert_eq!(respuestas.iter().filter(|r| r.0).count(), 1);
    assert_eq!(
        serde_json::to_value(&respuestas[0].1).unwrap(),
        serde_json::to_value(&respuestas[1].1).unwrap()
    );

    let detalle = db::obtener_detalle_grupo_con_balances(&pool, &grupo_id).unwrap();
    assert_eq!(detalle.gastos.len(), 1);
    assert_eq!(detalle.balances[0].pagado, dec!(10));
    assert_eq!(detalle.balances[0].le_corresponde, dec!(10));

    let conn = pool.lock().unwrap();
    for tabla in [
        "grupo_gastos",
        "grupo_gasto_divisiones",
        "usuario_cambios",
        "idempotencia_claves",
    ] {
        let cantidad: i64 = conn
            .query_row(&format!("SELECT COUNT(*) FROM {tabla}"), [], |fila| {
                fila.get(0)
            })
            .unwrap();
        assert_eq!(cantidad, 1, "Cantidad incorrecta en {tabla}");
    }
}

#[test]
fn idempotencia_fallida_revierte_gasto_cuotas_y_cambios() {
    let (pool, grupo_id, cuotas) = preparar_prueba_idempotencia();

    pool.lock()
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER fallar_clave
             BEFORE INSERT ON idempotencia_claves
             BEGIN
                 SELECT RAISE(ABORT, 'fallo de prueba');
             END;",
        )
        .unwrap();

    let ruta = format!("/grupos/{grupo_id}/gastos");
    let resultado = db::insertar_gasto_idempotente(
        &pool,
        GuardarGastoParams {
            grupo_id: &grupo_id,
            concepto: "Compra",
            monto: dec!(10),
            fecha: "2026-12-13",
            pagado_por: "u_ana",
            regla: ReglaDivision::PartesIguales,
            cuotas: &cuotas,
        },
        Some(("clave-prueba", "u_ana", &ruta, "hash-prueba")),
    );
    assert!(resultado.is_err());

    let conn = pool.lock().unwrap();
    for tabla in [
        "grupo_gastos",
        "grupo_gasto_divisiones",
        "usuario_cambios",
        "idempotencia_claves",
    ] {
        let cantidad: i64 = conn
            .query_row(&format!("SELECT COUNT(*) FROM {tabla}"), [], |fila| {
                fila.get(0)
            })
            .unwrap();
        assert_eq!(cantidad, 0, "Quedaron datos parciales en {tabla}");
    }
}

#[test]
fn invitaciones_cruzadas_concurrentes_crean_una_sola_solicitud() {
    use std::sync::Barrier;

    let pool = db::inicializar_db(":memory:").unwrap();
    db::insertar_usuario(&pool, &crear_usuario("ana", "ana", "ana@example.com")).unwrap();
    db::insertar_usuario(&pool, &crear_usuario("beto", "beto", "beto@example.com")).unwrap();

    let barrera = Barrier::new(2);
    let resultados = std::thread::scope(|alcance| {
        let mut hilos = Vec::new();
        for (emisor, receptor) in [("ana", "beto"), ("beto", "ana")] {
            let pool = &pool;
            let barrera = &barrera;
            hilos.push(alcance.spawn(move || {
                barrera.wait();
                db::crear_invitacion_amistad(pool, emisor, receptor)
            }));
        }
        hilos
            .into_iter()
            .map(|hilo| hilo.join().unwrap())
            .collect::<Vec<_>>()
    });

    assert_eq!(resultados.iter().filter(|r| r.is_ok()).count(), 1);
    let error = resultados.iter().find_map(|r| r.as_ref().err()).unwrap();
    assert_eq!(error.estado, axum::http::StatusCode::CONFLICT);

    let cantidad: i64 = pool
        .lock()
        .unwrap()
        .query_row("SELECT COUNT(*) FROM amistades", [], |fila| fila.get(0))
        .unwrap();
    assert_eq!(cantidad, 1);
}

#[test]
fn respuestas_concurrentes_no_sobrescriben_la_decision() {
    use std::sync::Barrier;

    let pool = db::inicializar_db(":memory:").unwrap();
    db::insertar_usuario(&pool, &crear_usuario("ana", "ana", "ana@example.com")).unwrap();
    db::insertar_usuario(&pool, &crear_usuario("beto", "beto", "beto@example.com")).unwrap();

    let invitacion = db::crear_invitacion_amistad(&pool, "ana", "beto").unwrap();
    let barrera = Barrier::new(2);

    let resultados = std::thread::scope(|alcance| {
        let mut hilos = Vec::new();
        for aceptar in [true, false] {
            let pool = &pool;
            let barrera = &barrera;
            let id = invitacion.id.as_str();
            hilos.push(alcance.spawn(move || {
                barrera.wait();
                db::responder_amistad_autorizada(pool, id, aceptar, "beto")
            }));
        }
        hilos
            .into_iter()
            .map(|hilo| hilo.join().unwrap())
            .collect::<Vec<_>>()
    });

    assert_eq!(resultados.iter().filter(|r| r.is_ok()).count(), 1);
    let respuesta = resultados.iter().find_map(|r| r.as_ref().ok()).unwrap();
    let error = resultados.iter().find_map(|r| r.as_ref().err()).unwrap();
    assert_eq!(error.estado, axum::http::StatusCode::CONFLICT);

    let guardada = db::obtener_amistad_por_id(&pool, &invitacion.id)
        .unwrap()
        .unwrap();
    assert_eq!(guardada.estado, respuesta.estado);
    assert_eq!(guardada.respondido_en, respuesta.respondido_en);
}

#[test]
fn indice_bloquea_amistades_activas_duplicadas_y_conserva_rechazadas() {
    let pool = db::inicializar_db(":memory:").unwrap();
    db::insertar_usuario(&pool, &crear_usuario("ana", "ana", "ana@example.com")).unwrap();
    db::insertar_usuario(&pool, &crear_usuario("beto", "beto", "beto@example.com")).unwrap();

    let invitacion = db::crear_invitacion_amistad(&pool, "ana", "beto").unwrap();

    {
        let conn = pool.lock().unwrap();
        let duplicado = conn.execute(
            "INSERT INTO amistades
             (id, usuario_emisor_id, usuario_receptor_id,
              estado, creado_en)
             VALUES ('duplicada', 'beto', 'ana',
                     'PENDIENTE', '2026-12-13T00:00:00Z')",
            [],
        );
        assert!(duplicado.is_err());
    }

    db::responder_amistad_autorizada(&pool, &invitacion.id, false, "beto").unwrap();

    let nueva = db::crear_invitacion_amistad(&pool, "beto", "ana").unwrap();
    assert_ne!(nueva.id, invitacion.id);

    let conn = pool.lock().unwrap();
    let cantidades: (i64, i64) = conn
        .query_row(
            "SELECT
            SUM(CASE WHEN estado = 'RECHAZADA' THEN 1 ELSE 0 END),
            SUM(CASE WHEN estado = 'PENDIENTE' THEN 1 ELSE 0 END)
         FROM amistades",
            [],
            |fila| Ok((fila.get(0)?, fila.get(1)?)),
        )
        .unwrap();
    assert_eq!(cantidades, (1, 1));
}

#[test]
fn bloqueo_envenenado_devuelve_error_sin_otro_panic() {
    let pool = db::inicializar_db(":memory:").unwrap();
    let copia = pool.clone();

    let resultado = std::thread::spawn(move || {
        let _guardia = copia.lock().unwrap();
        panic!("Fallo deliberado para probar el bloqueo");
    })
    .join();
    assert!(resultado.is_err());

    let usuario = crear_usuario("ana", "ana", "ana@example.com");
    assert!(db::insertar_usuario(&pool, &usuario).is_err());
    assert!(db::buscar_por_username(&pool, "ana").is_err());
    assert!(db::buscar_por_correo(&pool, "ana@example.com").is_err());
    assert!(db::buscar_por_id(&pool, "ana").is_err());
}

#[test]
fn detalle_rechaza_montos_porcentajes_y_reglas_corruptos() {
    for cambio in [
        "UPDATE grupo_gastos SET monto = 'incorrecto'",
        "UPDATE grupo_gasto_divisiones SET monto_cuota = 'incorrecto'",
        "UPDATE grupo_gasto_divisiones SET porcentaje = 'incorrecto'",
        "UPDATE grupo_gastos SET regla = 'REGLA_DESCONOCIDA'",
    ] {
        let (pool, grupo_id, cuotas) = preparar_prueba_idempotencia();
        db::insertar_gasto_con_divisiones(
            &pool,
            GuardarGastoParams {
                grupo_id: &grupo_id,
                concepto: "Compra",
                monto: dec!(10),
                fecha: "2026-12-13",
                pagado_por: "u_ana",
                regla: ReglaDivision::PartesIguales,
                cuotas: &cuotas,
            },
        )
        .unwrap();

        pool.lock().unwrap().execute(cambio, []).unwrap();

        let error = db::obtener_detalle_grupo_con_balances(&pool, &grupo_id).unwrap_err();
        assert_eq!(
            error.estado,
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "No se rechazó el cambio: {cambio}"
        );
    }
}
