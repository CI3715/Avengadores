use aplicacion::puertos::{RepositorioLibro, TransporteSincronizacion};
use chrono::Utc;
use dominio::{
    CodigoMoneda, CuentaCreada, EventoLibro, Monto, MovimientoRegistrado, TipoCuenta,
    TipoMovimiento,
};
use infraestructura::RepositorioSqlite;
use rusqlite::Connection;
use std::fs;
use tauri_app_lib::adaptadores::{TransporteCarpetaCompartida, TransporteGit};
use tauri_app_lib::sincronizacion::{inicializar_tablas_locales, OrquestadorSincronizacion};

fn crear_db_en_memoria(_dispositivo_id: &str) -> (RepositorioSqlite, Connection) {
    let repo = RepositorioSqlite::abrir_en_memoria().unwrap();
    let conn = Connection::open_in_memory().unwrap();
    inicializar_tablas_locales(&conn).unwrap();
    (repo, conn)
}

fn insertar_evento_prueba(repo: &mut RepositorioSqlite, evento: &EventoLibro) {
    repo.guardar_evento(evento).unwrap();
}

fn contar_eventos(repo: &RepositorioSqlite) -> usize {
    repo.listar_eventos().unwrap().len()
}

// ---------------------------------------------------------------------------
// 1. Pruebas de Contrato en Adaptadores (RNF-14, RNF-15)
// ---------------------------------------------------------------------------

#[test]
fn test_contrato_transporte_carpeta_compartida() {
    let temp_dir =
        std::env::temp_dir().join(format!("cc_test_contrato_carpeta_{}", uuid::Uuid::new_v4()));
    let transporte = TransporteCarpetaCompartida::nuevo(&temp_dir, "laptop_beto");

    // Escritura
    transporte
        .escribir_lote("lote_001", b"datos_cifrados_001")
        .unwrap();
    transporte.publicar_cambios().unwrap();

    // Lectura
    let leido = transporte.leer_lote("laptop_beto", "lote_001").unwrap();
    assert_eq!(leido, b"datos_cifrados_001");

    // Listado de lotes ordenados
    transporte
        .escribir_lote("lote_002", b"datos_cifrados_002")
        .unwrap();
    let lotes = transporte.listar_lotes_dispositivo("laptop_beto").unwrap();
    assert_eq!(lotes, vec!["lote_001", "lote_002"]);

    // Listado de dispositivos
    let disp = transporte.listar_dispositivos().unwrap();
    assert_eq!(disp, vec!["laptop_beto"]);

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_contrato_transporte_git() {
    let temp_dir =
        std::env::temp_dir().join(format!("cc_test_contrato_git_{}", uuid::Uuid::new_v4()));
    let transporte = TransporteGit::nuevo(&temp_dir, "pc_escritorio", None, None).unwrap();

    // Escritura y commit
    transporte
        .escribir_lote("lote_git_1", b"datos_git_bin")
        .unwrap();
    transporte.publicar_cambios().unwrap();

    // Lectura
    let leido = transporte.leer_lote("pc_escritorio", "lote_git_1").unwrap();
    assert_eq!(leido, b"datos_git_bin");

    // Listado
    let lotes = transporte
        .listar_lotes_dispositivo("pc_escritorio")
        .unwrap();
    assert_eq!(lotes, vec!["lote_git_1"]);

    let _ = fs::remove_dir_all(&temp_dir);
}

// ---------------------------------------------------------------------------
// 2. Escritura Atómica y Resistencia a Fallos
// ---------------------------------------------------------------------------

#[test]
fn test_escritura_atomica_y_resistencia_a_fallos() {
    let temp_dir =
        std::env::temp_dir().join(format!("cc_test_atomica_fallo_{}", uuid::Uuid::new_v4()));
    let transporte = TransporteCarpetaCompartida::nuevo(&temp_dir, "disp_resiliente");

    // Lote válido
    transporte
        .escribir_lote("lote_001", b"payload_valido_1")
        .unwrap();

    // Simular un archivo temporal (.tmp) que quedó a medio escribir por una caída de energía
    let dir_disp = temp_dir.join("disp_resiliente");
    let archivo_tmp_incompleto = dir_disp.join("lote_002.tmp");
    fs::write(&archivo_tmp_incompleto, b"datos_incompletos_corruptos").unwrap();

    // El listado de lotes debe ignorar archivos .tmp
    let lotes = transporte
        .listar_lotes_dispositivo("disp_resiliente")
        .unwrap();
    assert_eq!(
        lotes,
        vec!["lote_001"],
        "No debe incluir archivos .tmp en la lista de lotes válidos"
    );

    // El lote válido se lee íntegramente
    let datos = transporte.leer_lote("disp_resiliente", "lote_001").unwrap();
    assert_eq!(datos, b"payload_valido_1");

    let _ = fs::remove_dir_all(&temp_dir);
}

// ---------------------------------------------------------------------------
// 3. Simulación Multi-Dispositivo (The Backup & Sync Flow - Sección 2.8)
// ---------------------------------------------------------------------------

#[test]
fn test_simulacion_multidispositivo_convergencia_bidireccional() {
    let carpeta_compartida =
        std::env::temp_dir().join(format!("cc_sync_medio_{}", uuid::Uuid::new_v4()));

    // Instancia 1: Laptop de Beto
    let (mut repo_laptop, conn_laptop) = crear_db_en_memoria("laptop");
    let transporte_laptop = TransporteCarpetaCompartida::nuevo(&carpeta_compartida, "laptop");
    let frase_paso = Some("clave_secreta_12_caracteres".to_string());
    let orquestador_laptop =
        OrquestadorSincronizacion::nuevo(transporte_laptop, "laptop", frase_paso.clone());

    // Instancia 2: Teléfono de Beto
    let (mut repo_telefono, conn_telefono) = crear_db_en_memoria("telefono");
    let transporte_telefono = TransporteCarpetaCompartida::nuevo(&carpeta_compartida, "telefono");
    let orquestador_telefono =
        OrquestadorSincronizacion::nuevo(transporte_telefono, "telefono", frase_paso.clone());

    // 1. Laptop registra una cuenta inicial en USD
    let cuenta_id = uuid::Uuid::new_v4();
    let ev_cuenta = EventoLibro::CuentaCreada(CuentaCreada {
        id: uuid::Uuid::new_v4(),
        cuenta_id,
        nombre: "Efectivo USD".to_string(),
        tipo: TipoCuenta::Efectivo,
        moneda: CodigoMoneda::USD,
        saldo_inicial: rust_decimal::Decimal::ZERO,
        fecha_contable: None,
        timestamp: Utc::now(),
        dispositivo_origen: "laptop".to_string(),
    });
    insertar_evento_prueba(&mut repo_laptop, &ev_cuenta);

    // 2. Laptop registra un gasto de 20.00
    let ev_gasto_laptop = EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: uuid::Uuid::new_v4(),
        cuenta_id,
        tipo: TipoMovimiento::Gasto,
        monto: Monto {
            cantidad: rust_decimal::Decimal::new(2000, 2),
            moneda: CodigoMoneda::USD,
        },
        categoria_id: "Comida".to_string(),
        descripcion: "Almuerzo".to_string(),
        fecha: chrono::NaiveDate::from_ymd_opt(2026, 11, 24).unwrap(),
        timestamp: Utc::now(),
        dispositivo_origen: "laptop".to_string(),
    });
    insertar_evento_prueba(&mut repo_laptop, &ev_gasto_laptop);

    // 3. Teléfono (sin conexión) registra un ingreso de 50.00
    let ev_ingreso_tel = EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: uuid::Uuid::new_v4(),
        cuenta_id,
        tipo: TipoMovimiento::Ingreso,
        monto: Monto {
            cantidad: rust_decimal::Decimal::new(5000, 2),
            moneda: CodigoMoneda::USD,
        },
        categoria_id: "Trabajo".to_string(),
        descripcion: "Cobro trabajo".to_string(),
        fecha: chrono::NaiveDate::from_ymd_opt(2026, 11, 24).unwrap(),
        timestamp: Utc::now(),
        dispositivo_origen: "telefono".to_string(),
    });
    insertar_evento_prueba(&mut repo_telefono, &ev_ingreso_tel);

    assert_eq!(contar_eventos(&repo_laptop), 2);
    assert_eq!(contar_eventos(&repo_telefono), 1);

    // 4. Laptop sincroniza (envía 2 eventos a la carpeta)
    let informe_laptop_1 = orquestador_laptop
        .sincronizar_ahora(&mut repo_laptop, &conn_laptop)
        .unwrap();
    assert_eq!(informe_laptop_1.enviados, 2);
    assert_eq!(informe_laptop_1.recibidos, 0);

    // 5. Teléfono sincroniza (envía 1 evento y recibe los 2 de la laptop)
    let informe_tel_1 = orquestador_telefono
        .sincronizar_ahora(&mut repo_telefono, &conn_telefono)
        .unwrap();
    assert_eq!(informe_tel_1.enviados, 1);
    assert_eq!(informe_tel_1.recibidos, 2);
    assert_eq!(contar_eventos(&repo_telefono), 3);

    // 6. Laptop sincroniza nuevamente (recibe el 1 del teléfono)
    let informe_laptop_2 = orquestador_laptop
        .sincronizar_ahora(&mut repo_laptop, &conn_laptop)
        .unwrap();
    assert_eq!(informe_laptop_2.enviados, 0);
    assert_eq!(informe_laptop_2.recibidos, 1);
    assert_eq!(contar_eventos(&repo_laptop), 3);

    // 7. Ambos vuelven a sincronizar sin cambios nuevos -> 0 enviados, 0 recibidos
    let sincro_vacia_lap = orquestador_laptop
        .sincronizar_ahora(&mut repo_laptop, &conn_laptop)
        .unwrap();
    let sincro_vacia_tel = orquestador_telefono
        .sincronizar_ahora(&mut repo_telefono, &conn_telefono)
        .unwrap();
    assert_eq!(sincro_vacia_lap.enviados, 0);
    assert_eq!(sincro_vacia_lap.recibidos, 0);
    assert_eq!(sincro_vacia_tel.enviados, 0);
    assert_eq!(sincro_vacia_tel.recibidos, 0);

    // Ambos dispositivos tienen exactamente el mismo número de eventos (3)
    assert_eq!(contar_eventos(&repo_laptop), contar_eventos(&repo_telefono));

    let _ = fs::remove_dir_all(&carpeta_compartida);
}

// ---------------------------------------------------------------------------
// 4. Auditoría de Seguridad, Cifrado y Keyring (RF-INT-05, RF-INT-06, INV-16)
// ---------------------------------------------------------------------------

#[test]
fn test_auditoria_cifrado_y_cero_fuga_en_archivos() {
    let temp_dir = std::env::temp_dir().join(format!("cc_audit_cifrado_{}", uuid::Uuid::new_v4()));
    let (mut repo, conn) = crear_db_en_memoria("laptop");
    let transporte = TransporteCarpetaCompartida::nuevo(&temp_dir, "laptop");
    let frase = Some("SuperClaveSegura2026!".to_string());
    let orquestador = OrquestadorSincronizacion::nuevo(transporte.clone(), "laptop", frase);

    // Registrar evento con texto sensible
    let ev = EventoLibro::CuentaCreada(CuentaCreada {
        id: uuid::Uuid::new_v4(),
        cuenta_id: uuid::Uuid::new_v4(),
        nombre: "Cuenta Secreta en Suiza".to_string(),
        tipo: TipoCuenta::Banco,
        moneda: CodigoMoneda::EUR,
        saldo_inicial: rust_decimal::Decimal::ZERO,
        fecha_contable: None,
        timestamp: Utc::now(),
        dispositivo_origen: "laptop".to_string(),
    });
    insertar_evento_prueba(&mut repo, &ev);

    // Sincronizar (escribe el archivo cifrado)
    orquestador.sincronizar_ahora(&mut repo, &conn).unwrap();

    // Leer el archivo en bruto del disco
    let lotes = transporte.listar_lotes_dispositivo("laptop").unwrap();
    assert_eq!(lotes.len(), 1);
    let bytes_crudos = transporte.leer_lote("laptop", &lotes[0]).unwrap();

    // 1. Debe comenzar con Magic Bytes CCBK
    assert_eq!(&bytes_crudos[0..4], b"CCBK");

    // 2. No debe aparecer texto en claro de la cuenta ni montos (INV-16)
    let texto_crudo = String::from_utf8_lossy(&bytes_crudos);
    assert!(!texto_crudo.contains("Cuenta Secreta en Suiza"));
    assert!(!texto_crudo.contains("SuperClaveSegura2026!"));

    // 3. Intento de descifrar con contraseña incorrecta debe fallar
    let orquestador_intruso =
        OrquestadorSincronizacion::nuevo(transporte, "espia", Some("clave_equivocada".to_string()));
    let (mut repo_espia, conn_espia) = crear_db_en_memoria("espia");
    let err = orquestador_intruso.sincronizar_ahora(&mut repo_espia, &conn_espia);
    assert!(
        err.is_err(),
        "Descifrar con clave incorrecta debe ser rechazado tajantemente"
    );

    let _ = fs::remove_dir_all(&temp_dir);
}

#[test]
fn test_aislamiento_lote_remoto_corrupto_no_bloquea_publicacion() {
    let temp_dir = std::env::temp_dir().join(format!("cc_aisla_corrupto_{}", uuid::Uuid::new_v4()));
    let (mut repo_local, conn_local) = crear_db_en_memoria("disp_local");
    let transporte_remoto = TransporteCarpetaCompartida::nuevo(&temp_dir, "disp_corrupto");
    transporte_remoto
        .escribir_lote("lote_corrupto", b"NO_ES_CCBK_VALIDO")
        .unwrap();

    let ev_local = EventoLibro::CuentaCreada(CuentaCreada {
        id: uuid::Uuid::new_v4(),
        cuenta_id: uuid::Uuid::new_v4(),
        nombre: "Efectivo Local".into(),
        tipo: TipoCuenta::Efectivo,
        moneda: CodigoMoneda::USD,
        saldo_inicial: rust_decimal::Decimal::new(5000, 2),
        fecha_contable: None,
        timestamp: Utc::now(),
        dispositivo_origen: "disp_local".into(),
    });
    insertar_evento_prueba(&mut repo_local, &ev_local);

    let transporte_local = TransporteCarpetaCompartida::nuevo(&temp_dir, "disp_local");
    let orq = OrquestadorSincronizacion::nuevo(
        transporte_local.clone(),
        "disp_local",
        Some("clave_segura_de_prueba".into()),
    );
    let informe = orq.sincronizar_ahora(&mut repo_local, &conn_local).unwrap();
    assert_eq!(informe.rechazados, 1);
    assert_eq!(informe.enviados, 1);
    assert!(!informe.motivo_rechazos.is_empty());
    assert_eq!(
        transporte_local
            .listar_lotes_dispositivo("disp_local")
            .unwrap()
            .len(),
        1
    );

    let _ = fs::remove_dir_all(&temp_dir);
}
