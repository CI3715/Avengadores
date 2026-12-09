use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use aplicacion::{
    casos_de_uso::{
        AplicarCuotaDeGrupoDto, AplicarCuotaDeGrupoUseCase, ConsultarPatrimonioUseCase,
        CorregirMovimientoCmd, CorregirMovimientoUseCase, CrearCuentaCmd, CrearCuentaUseCase,
        ExportarLibroUseCase, GestionarMonedaBaseUseCase, GestionarMonedasUseCase,
        ImportarLibroUseCase, ObtenerDetalleCuentaUseCase, RegistrarMovimientoCmd,
        RegistrarMovimientoUseCase, RegistrarTasaUseCase,
    },
    dtos::{
        CambiarMonedaBaseDto, ConfigurarExportacionDto, CrearMonedaDto, ImportarLibroDto,
        RegistrarTasaDto,
    },
    puertos::{CifradorRespaldo, GeneradorId, Reloj, RepositorioImportacion, RepositorioLibro},
    ErrorAplicacion,
};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use dominio::{
    catalogo_categorias_base, CodigoMoneda, CuentaCreada, EventoLibro, Monto, MovimientoCorregido,
    MovimientoRegistrado, TasaRegistrada, TipoCategoria, TipoCuenta, TipoMovimiento,
};
use infraestructura::{
    CifradorXChaCha20, RepositorioEnMemoria, RepositorioSqlite, HEADER_LEN, MAGIC_BYTES,
    MSG_ERROR_CIFRADO,
};
use rust_decimal::Decimal;
use uuid::Uuid;

static LOCK_MONEDAS: Mutex<()> = Mutex::new(());

struct ArchivoTemporal {
    ruta: PathBuf,
}

impl ArchivoTemporal {
    fn nuevo(nombre: &str) -> Self {
        let ruta = std::env::temp_dir().join(format!("cc_test_{}_{}", Uuid::new_v4(), nombre));
        Self { ruta }
    }
}

impl Drop for ArchivoTemporal {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.ruta);
        let wal = PathBuf::from(format!("{}-wal", self.ruta.display()));
        let shm = PathBuf::from(format!("{}-shm", self.ruta.display()));
        let journal = PathBuf::from(format!("{}-journal", self.ruta.display()));
        let _ = fs::remove_file(wal);
        let _ = fs::remove_file(shm);
        let _ = fs::remove_file(journal);
    }
}

struct RelojIncremental {
    base: DateTime<Utc>,
    paso: AtomicUsize,
}

impl RelojIncremental {
    fn desde_iso(iso: &str) -> Self {
        Self {
            base: iso.parse().expect("timestamp ISO válido"),
            paso: AtomicUsize::new(0),
        }
    }
}

impl Reloj for RelojIncremental {
    fn ahora(&self) -> DateTime<Utc> {
        let secs = self.paso.fetch_add(1, Ordering::SeqCst) as i64;
        self.base + chrono::Duration::seconds(secs)
    }
}

struct GeneradorIdsFijo(AtomicUsize);

impl GeneradorIdsFijo {
    fn con_semilla(semilla: usize) -> Self {
        Self(AtomicUsize::new(semilla))
    }
}

impl GeneradorId for GeneradorIdsFijo {
    fn nuevo_id(&self) -> Uuid {
        let n = self.0.fetch_add(1, Ordering::SeqCst) + 1;
        Uuid::from_u128(n as u128)
    }
}

fn dec(s: &str) -> Decimal {
    s.parse().expect("decimal válido")
}

fn fecha(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("fecha válida")
}

fn categoria_por_tipo(tipo: TipoCategoria) -> String {
    catalogo_categorias_base()
        .into_iter()
        .find(|c| c.tipo == tipo)
        .expect("categoría base")
        .id
}

#[test]
fn round_trip_cifrado_real_en_disco_sqlite() {
    let _guard = LOCK_MONEDAS.lock().unwrap();
    dominio::limpiar_monedas_personalizadas();

    let db_origen = ArchivoTemporal::nuevo("origen_roundtrip.db");
    let db_destino = ArchivoTemporal::nuevo("destino_roundtrip.db");
    let archivo_respaldo = ArchivoTemporal::nuevo("respaldo_roundtrip.ccbk");

    let reloj = RelojIncremental::desde_iso("2026-11-24T10:00:00Z");
    let gen = GeneradorIdsFijo::con_semilla(100);
    let cifrador = CifradorXChaCha20;

    let mut repo_origen =
        RepositorioSqlite::abrir_en_archivo(&db_origen.ruta).expect("abrir SQLite origen");

    GestionarMonedasUseCase::nuevo(&mut repo_origen, &reloj, &gen, "pc-origen")
        .crear(CrearMonedaDto {
            codigo: "BTC".into(),
            nombre: "Bitcoin".into(),
            simbolo: "₿".into(),
            decimales: 8,
        })
        .expect("crear BTC");

    let cuenta_usd = CrearCuentaUseCase::nuevo(&mut repo_origen, &reloj, &gen, "pc-origen")
        .ejecutar(CrearCuentaCmd {
            nombre: "Banesco USD".into(),
            tipo: "banco".into(),
            moneda: "USD".into(),
            saldo_inicial: dec("500.00"),
        })
        .expect("crear cuenta USD");

    let cuenta_btc = CrearCuentaUseCase::nuevo(&mut repo_origen, &reloj, &gen, "pc-origen")
        .ejecutar(CrearCuentaCmd {
            nombre: "Cold Wallet BTC".into(),
            tipo: "billetera_digital".into(),
            moneda: "BTC".into(),
            saldo_inicial: dec("0.25000000"),
        })
        .expect("crear cuenta BTC");

    let cat_ingreso = categoria_por_tipo(TipoCategoria::Ingreso);
    let cat_gasto = categoria_por_tipo(TipoCategoria::Gasto);

    RegistrarMovimientoUseCase::nuevo(&mut repo_origen, &reloj, &gen, "pc-origen")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta_usd.id.clone(),
            tipo_movimiento: "Ingreso".into(),
            monto: dec("250.00"),
            moneda: "USD".into(),
            categoria_id: cat_ingreso,
            descripcion: "Pago freelance confidencial".into(),
            fecha: fecha(2026, 11, 20),
        })
        .expect("registrar ingreso USD");

    let gasto_usd = RegistrarMovimientoUseCase::nuevo(&mut repo_origen, &reloj, &gen, "pc-origen")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta_usd.id.clone(),
            tipo_movimiento: "Gasto".into(),
            monto: dec("100.00"),
            moneda: "USD".into(),
            categoria_id: cat_gasto,
            descripcion: "Compra equipo".into(),
            fecha: fecha(2026, 11, 21),
        })
        .expect("registrar gasto USD");

    CorregirMovimientoUseCase::nuevo(&mut repo_origen, &reloj, &gen, "pc-origen")
        .ejecutar(CorregirMovimientoCmd {
            cuenta_id: cuenta_usd.id.clone(),
            movimiento_original_id: gasto_usd.id,
            nuevo_monto: dec("75.00"),
            nueva_categoria_id: None,
            nueva_descripcion: Some("Compra equipo ajustada".into()),
            nueva_fecha: Some(fecha(2026, 11, 22)),
        })
        .expect("corregir gasto USD");

    AplicarCuotaDeGrupoUseCase::nuevo(&mut repo_origen, &reloj, &gen, "pc-origen")
        .ejecutar(
            "nazareth",
            0,
            1,
            &[AplicarCuotaDeGrupoDto {
                evento_servidor_id: "srv-cuota-1".into(),
                usuario_id: "nazareth".into(),
                grupo_id: "grp-1".into(),
                gasto_id: "gst-1".into(),
                nombre_grupo: "Equipo Avengadores".into(),
                concepto: "Servidor".into(),
                cuenta_id: Uuid::parse_str(&cuenta_usd.id).unwrap(),
                moneda: "USD".into(),
                monto: dec("25.00"),
                fecha: fecha(2026, 11, 23),
                incluye_redondeo: false,
                categoria_id: None,
            }],
        )
        .expect("aplicar cuota de grupo");

    RegistrarTasaUseCase::nuevo(&mut repo_origen, &reloj, &gen, "pc-origen")
        .ejecutar(RegistrarTasaDto {
            moneda_origen: "BTC".into(),
            moneda_destino: "USD".into(),
            valor: dec("80000.00"),
            fecha: fecha(2026, 11, 23),
            fuente: "Binance".into(),
        })
        .expect("registrar tasa BTC/USD");

    GestionarMonedaBaseUseCase::nuevo(&mut repo_origen, &reloj, &gen, "pc-origen")
        .cambiar(CambiarMonedaBaseDto {
            nueva_moneda_base: "USD".into(),
        })
        .expect("fijar moneda base USD");

    let eventos_origen = repo_origen.listar_eventos().expect("listar origen");
    let patrimonio_origen = ConsultarPatrimonioUseCase::nuevo(&repo_origen)
        .ejecutar(Some(fecha(2026, 11, 24)))
        .expect("patrimonio origen");

    let frase = "frase-super-segura-entrega8";
    let res_export = ExportarLibroUseCase::nuevo(&repo_origen, &reloj)
        .con_cifrador(&cifrador)
        .ejecutar(ConfigurarExportacionDto {
            frase_de_paso: Some(frase.into()),
        })
        .expect("exportar cifrado");

    assert!(res_export.cifrado);
    assert!(res_export.advertencia.is_none());
    assert_eq!(res_export.cantidad_eventos, eventos_origen.len());
    assert!(res_export.bytes.starts_with(MAGIC_BYTES));

    fs::write(&archivo_respaldo.ruta, &res_export.bytes).expect("escribir archivo cifrado");
    let bytes_disco = fs::read(&archivo_respaldo.ruta).expect("leer archivo cifrado");
    assert!(cifrador.esta_cifrado(&bytes_disco));

    let contenido_lossy = String::from_utf8_lossy(&bytes_disco);
    assert!(!contenido_lossy.contains("Pago freelance confidencial"));
    assert!(!contenido_lossy.contains("Banesco USD"));

    // Simular restauración en frío en una máquina nueva sin monedas en memoria
    dominio::limpiar_monedas_personalizadas();

    let mut repo_destino =
        RepositorioSqlite::abrir_en_archivo(&db_destino.ruta).expect("abrir SQLite destino");

    let resumen_1 = ImportarLibroUseCase::nuevo(&mut repo_destino)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: bytes_disco.clone(),
            frase_de_paso: Some(frase.into()),
        })
        .expect("primera importación");

    assert_eq!(resumen_1.nuevos, eventos_origen.len());
    assert_eq!(resumen_1.repetidos, 0);
    assert!(resumen_1.rechazados.is_empty());
    assert_eq!(
        resumen_1.mensaje_resumen,
        format!("{} nuevos, 0 ya existían", eventos_origen.len())
    );

    // Segunda pasada idempotente
    let resumen_2 = ImportarLibroUseCase::nuevo(&mut repo_destino)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: bytes_disco,
            frase_de_paso: Some(frase.into()),
        })
        .expect("segunda importación idempotente");

    assert_eq!(resumen_2.nuevos, 0);
    assert_eq!(resumen_2.repetidos, eventos_origen.len());
    assert!(resumen_2.rechazados.is_empty());

    // Reapertura desde disco
    drop(repo_destino);
    let repo_reabierto =
        RepositorioSqlite::abrir_en_archivo(&db_destino.ruta).expect("reabrir SQLite destino");
    let eventos_reabiertos = repo_reabierto.listar_eventos().expect("listar reabierto");
    assert_eq!(eventos_reabiertos, eventos_origen);

    let patrimonio_destino = ConsultarPatrimonioUseCase::nuevo(&repo_reabierto)
        .ejecutar(Some(fecha(2026, 11, 24)))
        .expect("patrimonio destino");

    assert_eq!(
        patrimonio_destino.moneda_base,
        patrimonio_origen.moneda_base
    );
    assert_eq!(
        patrimonio_destino.total_consolidado,
        patrimonio_origen.total_consolidado
    );
    assert_eq!(patrimonio_destino.cuentas.len(), 2);
    assert_eq!(
        patrimonio_destino
            .cuentas
            .iter()
            .find(|c| c.cuenta_id == cuenta_btc.id)
            .unwrap()
            .saldo,
        dec("0.25000000")
    );
    assert!(dominio::buscar_moneda_personalizada("BTC").is_some());

    dominio::limpiar_monedas_personalizadas();
}

#[test]
fn rechazo_contrasena_incorrecta_falta_frase_magic_y_tamper_sin_alterar_sqlite() {
    let db_local = ArchivoTemporal::nuevo("rechazos.db");
    let db_fuente = ArchivoTemporal::nuevo("fuente_rechazos.db");
    let reloj = RelojIncremental::desde_iso("2026-11-24T11:00:00Z");
    let gen = GeneradorIdsFijo::con_semilla(500);
    let cifrador = CifradorXChaCha20;

    let mut repo_local =
        RepositorioSqlite::abrir_en_archivo(&db_local.ruta).expect("abrir SQLite local");
    CrearCuentaUseCase::nuevo(&mut repo_local, &reloj, &gen, "pc-local")
        .ejecutar(CrearCuentaCmd {
            nombre: "Cuenta Local Intacta".into(),
            tipo: "efectivo".into(),
            moneda: "USD".into(),
            saldo_inicial: dec("100.00"),
        })
        .expect("crear cuenta local");

    let eventos_antes = repo_local.listar_eventos().expect("listar antes");

    let mut repo_fuente =
        RepositorioSqlite::abrir_en_archivo(&db_fuente.ruta).expect("abrir SQLite fuente");
    CrearCuentaUseCase::nuevo(&mut repo_fuente, &reloj, &gen, "pc-remoto")
        .ejecutar(CrearCuentaCmd {
            nombre: "Cuenta Remota".into(),
            tipo: "banco".into(),
            moneda: "EUR".into(),
            saldo_inicial: dec("300.00"),
        })
        .expect("crear cuenta remota");

    let res_export = ExportarLibroUseCase::nuevo(&repo_fuente, &reloj)
        .con_cifrador(&cifrador)
        .ejecutar(ConfigurarExportacionDto {
            frase_de_paso: Some("clave-correcta-2026".into()),
        })
        .expect("exportar cifrado");

    // 1. Falta de frase (None)
    let err_sin_frase = ImportarLibroUseCase::nuevo(&mut repo_local)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: res_export.bytes.clone(),
            frase_de_paso: None,
        })
        .expect_err("debe rechazar archivo cifrado sin frase");
    assert_eq!(
        err_sin_frase.a_dto().mensaje,
        "El archivo está cifrado. Ingresa la frase de paso para descifrarlo."
    );

    // 2. Frase vacía / en blanco
    let err_frase_vacia = ImportarLibroUseCase::nuevo(&mut repo_local)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: res_export.bytes.clone(),
            frase_de_paso: Some("   ".into()),
        })
        .expect_err("debe rechazar frase en blanco");
    assert_eq!(err_frase_vacia.a_dto().mensaje, MSG_ERROR_CIFRADO);

    // 3. Contraseña incorrecta
    let err_pass_mala = ImportarLibroUseCase::nuevo(&mut repo_local)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: res_export.bytes.clone(),
            frase_de_paso: Some("clave-erronea".into()),
        })
        .expect_err("debe rechazar contraseña incorrecta");
    assert_eq!(err_pass_mala.a_dto().mensaje, MSG_ERROR_CIFRADO);

    // 4. Magic bytes manipulados (CCBK -> XCBK)
    let mut bytes_xcbk = res_export.bytes.clone();
    bytes_xcbk[0] = b'X';
    assert_eq!(&bytes_xcbk[0..4], b"XCBK");
    let err_magic = ImportarLibroUseCase::nuevo(&mut repo_local)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: bytes_xcbk,
            frase_de_paso: Some("clave-correcta-2026".into()),
        })
        .expect_err("debe rechazar magic bytes XCBK");
    assert_eq!(err_magic.a_dto().mensaje, MSG_ERROR_CIFRADO);

    // 5. Tamper test: 1 bit alterado en el ciphertext
    let mut bytes_tampered = res_export.bytes;
    assert!(bytes_tampered.len() > HEADER_LEN + 5);
    bytes_tampered[HEADER_LEN + 5] ^= 0x01;
    let err_tamper = ImportarLibroUseCase::nuevo(&mut repo_local)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: bytes_tampered,
            frase_de_paso: Some("clave-correcta-2026".into()),
        })
        .expect_err("debe detectar alteración de 1 bit en ciphertext");
    assert_eq!(err_tamper.a_dto().mensaje, MSG_ERROR_CIFRADO);

    // Verificar que SQLite no sufrió ninguna alteración ni en memoria ni en disco
    assert_eq!(repo_local.listar_eventos().unwrap(), eventos_antes);
    drop(repo_local);
    let repo_reabierto =
        RepositorioSqlite::abrir_en_archivo(&db_local.ruta).expect("reabrir SQLite");
    assert_eq!(repo_reabierto.listar_eventos().unwrap(), eventos_antes);
}

#[test]
fn colision_maliciosa_rf_int_02_duplicados_intra_archivo_y_atomicidad_acid() {
    let db_path = ArchivoTemporal::nuevo("acid_colision.db");
    let mut repo = RepositorioSqlite::abrir_en_archivo(&db_path.ruta).expect("abrir SQLite");

    let id_colision = Uuid::from_u128(1001);
    let cuenta_id = Uuid::from_u128(2001);
    let ts_base = Utc.with_ymd_and_hms(2026, 11, 24, 12, 0, 0).unwrap();

    let evento_local = EventoLibro::CuentaCreada(CuentaCreada {
        id: id_colision,
        cuenta_id,
        nombre: "Cuenta Original Legítima".into(),
        tipo: TipoCuenta::Banco,
        moneda: CodigoMoneda::USD,
        saldo_inicial: dec("1000.00"),
        fecha_contable: None,
        timestamp: ts_base,
        dispositivo_origen: "pc-local".into(),
    });
    repo.guardar_evento(&evento_local)
        .expect("guardar evento local");

    // Archivo importado con: evento válido 1, colisión maliciosa sobre id_colision,
    // evento válido 2 y un duplicado idéntico intra-archivo de evento válido 2.
    let ev_valido_1 = EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: Uuid::from_u128(1002),
        cuenta_id,
        tipo: TipoMovimiento::Ingreso,
        monto: Monto::nuevo(dec("250.00"), CodigoMoneda::USD).unwrap(),
        categoria_id: categoria_por_tipo(TipoCategoria::Ingreso),
        descripcion: "Ingreso válido".into(),
        fecha: fecha(2026, 11, 24),
        timestamp: ts_base + chrono::Duration::seconds(1),
        dispositivo_origen: "pc-remoto".into(),
    });

    let ev_colision = EventoLibro::CuentaCreada(CuentaCreada {
        id: id_colision,
        cuenta_id,
        nombre: "Cuenta Alterada Maliciosamente".into(),
        tipo: TipoCuenta::Banco,
        moneda: CodigoMoneda::USD,
        saldo_inicial: dec("999999.00"),
        fecha_contable: None,
        timestamp: ts_base,
        dispositivo_origen: "pc-atacante".into(),
    });

    let ev_valido_2 = EventoLibro::TasaRegistrada(TasaRegistrada {
        id: Uuid::from_u128(1003),
        moneda_origen: "EUR".into(),
        moneda_destino: "USD".into(),
        valor: dec("1.08"),
        fecha: fecha(2026, 11, 24),
        fuente: "BCE".into(),
        timestamp: ts_base + chrono::Duration::seconds(2),
        dispositivo_origen: "pc-remoto".into(),
    });

    let candidatos = vec![
        ev_valido_1.clone(),
        ev_colision,
        ev_valido_2.clone(),
        ev_valido_2.clone(),
    ];
    let mut ndjson = format!("CC_EXPORT_V1|2026-11-24T12:05:00Z|{}\n", candidatos.len());
    for ev in &candidatos {
        ndjson.push_str(&serde_json::to_string(ev).unwrap());
        ndjson.push('\n');
    }

    let resumen = ImportarLibroUseCase::nuevo(&mut repo)
        .ejecutar(ImportarLibroDto {
            bytes: ndjson.into_bytes(),
            frase_de_paso: None,
        })
        .expect("importación parcial con colisión registrada");

    assert_eq!(resumen.nuevos, 2);
    assert_eq!(resumen.repetidos, 1);
    assert_eq!(resumen.rechazados.len(), 1);
    assert_eq!(resumen.rechazados[0].id, id_colision.to_string());
    assert_eq!(
        resumen.mensaje_resumen,
        "2 nuevos, 1 ya existían, 1 rechazados por colisión"
    );

    let eventos_tras_import = repo.listar_eventos().unwrap();
    assert_eq!(eventos_tras_import.len(), 3);
    assert_eq!(eventos_tras_import[0], evento_local);
    assert_eq!(eventos_tras_import[1], ev_valido_1);
    assert_eq!(eventos_tras_import[2], ev_valido_2);

    // Atomicidad ACID: provocar fallo SQLite en el segundo evento y verificar rollback del primero
    let ev_antes_fallo = EventoLibro::TasaRegistrada(TasaRegistrada {
        id: Uuid::from_u128(1004),
        moneda_origen: "USD".into(),
        moneda_destino: "VES".into(),
        valor: dec("45.00"),
        fecha: fecha(2026, 11, 24),
        fuente: "BCV".into(),
        timestamp: ts_base + chrono::Duration::seconds(3),
        dispositivo_origen: "pc-remoto".into(),
    });
    let ev_dispara_fallo = EventoLibro::TasaRegistrada(TasaRegistrada {
        id: Uuid::from_u128(1005),
        moneda_origen: "USDT".into(),
        moneda_destino: "VES".into(),
        valor: dec("46.00"),
        fecha: fecha(2026, 11, 24),
        fuente: "P2P".into(),
        timestamp: ts_base + chrono::Duration::seconds(4),
        dispositivo_origen: "pc-remoto".into(),
    });

    {
        let conn = repo.conexion_mutex().lock().unwrap();
        let sql_trigger = format!(
            "CREATE TEMP TRIGGER fallo_acid_test
             BEFORE INSERT ON eventos_libro
             WHEN NEW.id = '{}'
             BEGIN
                 SELECT RAISE(ABORT, 'Fallo inducido a mitad de transacción');
             END;",
            ev_dispara_fallo.id()
        );
        conn.execute_batch(&sql_trigger)
            .expect("crear trigger temporal");
    }

    let err_tx = repo
        .aplicar_importacion_transaccional(&[ev_antes_fallo.clone(), ev_dispara_fallo.clone()])
        .expect_err("la transacción debe fallar en el segundo evento");
    assert!(matches!(err_tx, ErrorAplicacion::Repositorio(_)));

    // Verificar en memoria y reabriendo desde disco que ev_antes_fallo fue revertido (rollback)
    let eventos_post_rollback = repo.listar_eventos().unwrap();
    assert_eq!(eventos_post_rollback.len(), 3);
    assert!(!eventos_post_rollback
        .iter()
        .any(|e| e.id() == ev_antes_fallo.id()));

    drop(repo);
    let repo_reabierto =
        RepositorioSqlite::abrir_en_archivo(&db_path.ruta).expect("reabrir SQLite");
    assert_eq!(repo_reabierto.listar_eventos().unwrap().len(), 3);
}

#[test]
fn reapertura_disco_y_ordenamiento_subsegundo_sqlite() {
    let db_path = ArchivoTemporal::nuevo("orden_subsegundo.db");
    let cuenta_id = Uuid::from_u128(3001);
    let mov_id = Uuid::from_u128(3002);
    let corr_id = Uuid::from_u128(3003);

    let ts_cuenta = Utc.with_ymd_and_hms(2026, 11, 24, 11, 59, 59).unwrap();
    let ts_mov_exacto = Utc.with_ymd_and_hms(2026, 11, 24, 12, 0, 0).unwrap();
    let ts_corr_subsegundo = ts_mov_exacto + chrono::Duration::milliseconds(500);

    let ev_cuenta = EventoLibro::CuentaCreada(CuentaCreada {
        id: Uuid::from_u128(3000),
        cuenta_id,
        nombre: "Efectivo Orden".into(),
        tipo: TipoCuenta::Efectivo,
        moneda: CodigoMoneda::USD,
        saldo_inicial: dec("200.00"),
        fecha_contable: None,
        timestamp: ts_cuenta,
        dispositivo_origen: "disp-a".into(),
    });

    let ev_mov = EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: mov_id,
        cuenta_id,
        tipo: TipoMovimiento::Gasto,
        monto: Monto::nuevo(dec("80.00"), CodigoMoneda::USD).unwrap(),
        categoria_id: categoria_por_tipo(TipoCategoria::Gasto),
        descripcion: "Compra".into(),
        fecha: fecha(2026, 11, 24),
        timestamp: ts_mov_exacto,
        dispositivo_origen: "disp-b".into(),
    });

    let ev_corr = EventoLibro::MovimientoCorregido(MovimientoCorregido {
        id: corr_id,
        cuenta_id,
        movimiento_original_id: mov_id,
        monto_ajuste: Monto::nuevo(dec("30.00"), CodigoMoneda::USD).unwrap(),
        nuevo_monto_vigente: Monto::nuevo(dec("50.00"), CodigoMoneda::USD).unwrap(),
        nueva_categoria_id: None,
        nueva_descripcion: Some("Compra corregida".into()),
        nueva_fecha: None,
        timestamp: ts_corr_subsegundo,
        dispositivo_origen: "disp-a".into(),
    });

    // Evento adicional en el mismo segundo exacto 12:00:00Z con dispositivo_origen menor ("disp-a" < "disp-b")
    let ev_empate = EventoLibro::TasaRegistrada(TasaRegistrada {
        id: Uuid::from_u128(3004),
        moneda_origen: "EUR".into(),
        moneda_destino: "USD".into(),
        valor: dec("1.10"),
        fecha: fecha(2026, 11, 24),
        fuente: "ECB".into(),
        timestamp: ts_mov_exacto,
        dispositivo_origen: "disp-a".into(),
    });

    {
        let mut repo = RepositorioSqlite::abrir_en_archivo(&db_path.ruta).expect("abrir SQLite");
        // Insertar explícitamente con strings "12:00:00Z" y "12:00:00.500Z" en la columna timestamp
        // (orden lexicográfico SQLite erróneo: "12:00:00.500Z" < "12:00:00Z")
        // e insertando primero la corrección y después el movimiento original.
        {
            let conn = repo.conexion_mutex().lock().unwrap();
            let insertar = |ev: &EventoLibro, ts_col: &str| {
                conn.execute(
                    "INSERT INTO eventos_libro (id, tipo, timestamp, dispositivo_origen, payload)
                     VALUES (?1, ?2, ?3, ?4, ?5);",
                    infraestructura::rusqlite::params![
                        ev.id().to_string(),
                        ev.tipo_str(),
                        ts_col,
                        ev.dispositivo_origen(),
                        serde_json::to_string(ev).unwrap()
                    ],
                )
                .unwrap();
            };
            insertar(&ev_corr, "2026-11-24T12:00:00.500Z");
            insertar(&ev_mov, "2026-11-24T12:00:00Z");
            insertar(&ev_empate, "2026-11-24T12:00:00Z");
        }
        repo.guardar_evento(&ev_cuenta).unwrap();
    }

    // Reabrir desde disco y verificar orden canónico exacto
    let repo_reabierto =
        RepositorioSqlite::abrir_en_archivo(&db_path.ruta).expect("reabrir SQLite");
    let eventos = repo_reabierto.listar_eventos().expect("listar eventos");
    assert_eq!(eventos.len(), 4);
    assert_eq!(eventos[0].id(), ev_cuenta.id());
    assert_eq!(eventos[1].id(), ev_empate.id()); // 12:00:00Z, disp-a
    assert_eq!(eventos[2].id(), ev_mov.id()); // 12:00:00Z, disp-b
    assert_eq!(eventos[3].id(), ev_corr.id()); // 12:00:00.500Z

    let detalle = ObtenerDetalleCuentaUseCase::nuevo(&repo_reabierto)
        .ejecutar(&cuenta_id.to_string())
        .expect("detalle cuenta sin fallo de corrección previa al original");
    assert_eq!(detalle.saldo_actual, dec("150.00"));

    let patrimonio = ConsultarPatrimonioUseCase::nuevo(&repo_reabierto)
        .ejecutar(Some(fecha(2026, 11, 24)))
        .expect("patrimonio correcto tras reapertura");
    assert_eq!(patrimonio.total_consolidado, Some(dec("150.00")));
}

#[test]
fn repositorio_en_memoria_importacion_mantiene_orden_canonico() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let cuenta_id = Uuid::from_u128(4001);
    let mov_id = Uuid::from_u128(4002);
    let ts_mov = Utc.with_ymd_and_hms(2026, 11, 24, 12, 0, 0).unwrap();
    let ts_corr = ts_mov + chrono::Duration::milliseconds(500);

    let ev_corr = EventoLibro::MovimientoCorregido(MovimientoCorregido {
        id: Uuid::from_u128(4003),
        cuenta_id,
        movimiento_original_id: mov_id,
        monto_ajuste: Monto::nuevo(dec("10.00"), CodigoMoneda::USD).unwrap(),
        nuevo_monto_vigente: Monto::nuevo(dec("40.00"), CodigoMoneda::USD).unwrap(),
        nueva_categoria_id: None,
        nueva_descripcion: None,
        nueva_fecha: None,
        timestamp: ts_corr,
        dispositivo_origen: "disp-a".into(),
    });
    let ev_mov = EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: mov_id,
        cuenta_id,
        tipo: TipoMovimiento::Gasto,
        monto: Monto::nuevo(dec("50.00"), CodigoMoneda::USD).unwrap(),
        categoria_id: categoria_por_tipo(TipoCategoria::Gasto),
        descripcion: "Prueba".into(),
        fecha: fecha(2026, 11, 24),
        timestamp: ts_mov,
        dispositivo_origen: "disp-a".into(),
    });

    // Pasamos corrección antes que el movimiento original para comprobar ordenamiento canónico
    let resumen = repo
        .aplicar_importacion_transaccional(&[ev_corr.clone(), ev_mov.clone()])
        .expect("importación en memoria");
    assert_eq!(resumen.nuevos, 2);
    assert_eq!(resumen.repetidos, 0);
    assert!(resumen.rechazados.is_empty());

    let listados = repo.listar_eventos().unwrap();
    assert_eq!(listados[0].id(), ev_mov.id());
    assert_eq!(listados[1].id(), ev_corr.id());
}
