use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use aplicacion::{
    casos_de_uso::{
        ConsultarPatrimonioUseCase, CorregirMovimientoCmd, CorregirMovimientoUseCase,
        CrearCategoriaCmd, CrearCategoriaUseCase, CrearCuentaCmd, CrearCuentaUseCase,
        EliminarTasaUseCase, ExportarLibroUseCase, GestionarMonedaBaseUseCase,
        GestionarMonedasUseCase, ImportarLibroUseCase, RegistrarMovimientoCmd,
        RegistrarMovimientoUseCase, RegistrarTasaUseCase, FORMATO_EXPORTACION_V1,
    },
    dtos::{
        CambiarMonedaBaseDto, ColisionImportacionDto, ConfigurarExportacionDto, CrearMonedaDto,
        EliminarTasaDto, ImportarLibroDto, RegistrarTasaDto, ResumenImportacionDto,
    },
    puertos::{CifradorRespaldo, GeneradorId, Reloj, RepositorioImportacion, RepositorioLibro},
    ErrorAplicacion,
};
use chrono::{DateTime, NaiveDate, Utc};
use dominio::{
    fusionar_evento, ordenar_eventos_canonicamente, CodigoMoneda, CuentaCreada, EventoLibro,
    GastoDeGrupoAplicado, Monto, MovimientoRegistrado, ResultadoFusion, TipoCuenta, TipoMovimiento,
};
use rust_decimal::Decimal;
use uuid::Uuid;

static LOCK_MONEDAS: Mutex<()> = Mutex::new(());

#[derive(Default)]
struct RepositorioImportacionEnMemoria {
    eventos: Vec<EventoLibro>,
}

impl RepositorioLibro for RepositorioImportacionEnMemoria {
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion> {
        if !self.eventos.iter().any(|e| e.id() == evento.id()) {
            self.eventos.push(evento.clone());
        }
        Ok(())
    }

    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion> {
        Ok(self.eventos.clone())
    }

    fn existe_cuenta_con_nombre(&self, nombre: &str) -> Result<bool, ErrorAplicacion> {
        Ok(self.eventos.iter().any(|evento| {
            matches!(
                evento,
                EventoLibro::CuentaCreada(cuenta)
                    if cuenta.nombre.trim().eq_ignore_ascii_case(nombre.trim())
            )
        }))
    }
}

impl RepositorioImportacion for RepositorioImportacionEnMemoria {
    fn aplicar_importacion_transaccional(
        &mut self,
        eventos_candidatos: &[EventoLibro],
    ) -> Result<ResumenImportacionDto, ErrorAplicacion> {
        let mut existentes: HashMap<Uuid, EventoLibro> =
            self.eventos.iter().map(|e| (e.id(), e.clone())).collect();

        let mut nuevos_eventos = Vec::new();
        let mut nuevos = 0usize;
        let mut repetidos = 0usize;
        let mut rechazados = Vec::new();

        for candidato in eventos_candidatos {
            match fusionar_evento(&existentes, candidato.clone()) {
                ResultadoFusion::Aceptado => {
                    existentes.insert(candidato.id(), candidato.clone());
                    nuevos_eventos.push(candidato.clone());
                    nuevos += 1;
                }
                ResultadoFusion::YaExistente => {
                    repetidos += 1;
                }
                ResultadoFusion::RechazadoColision { id, motivo } => {
                    rechazados.push(ColisionImportacionDto {
                        id: id.to_string(),
                        motivo,
                    });
                }
            }
        }

        self.eventos.extend(nuevos_eventos);
        ordenar_eventos_canonicamente(&mut self.eventos);

        let mensaje_resumen = if rechazados.is_empty() {
            format!("{} nuevos, {} ya existían", nuevos, repetidos)
        } else {
            format!(
                "{} nuevos, {} ya existían, {} rechazados por colisión",
                nuevos,
                repetidos,
                rechazados.len()
            )
        };

        Ok(ResumenImportacionDto {
            nuevos,
            repetidos,
            rechazados,
            mensaje_resumen,
        })
    }
}

struct RelojFijo(DateTime<Utc>);

impl RelojFijo {
    fn desde_iso(iso: &str) -> Self {
        Self(iso.parse().expect("timestamp ISO válido"))
    }
}

impl Reloj for RelojFijo {
    fn ahora(&self) -> DateTime<Utc> {
        self.0
    }
}

#[derive(Default)]
struct GeneradorIdsSecuencial(AtomicUsize);

impl GeneradorId for GeneradorIdsSecuencial {
    fn nuevo_id(&self) -> Uuid {
        let n = self.0.fetch_add(1, Ordering::SeqCst) + 1;
        Uuid::from_u128(n as u128)
    }
}

/// Doble en memoria que simula el contrato de envoltorio cifrado con magic bytes `CCBK`.
struct CifradorFake;

const FAKE_MAGIC: &[u8; 4] = b"CCBK";

impl CifradorRespaldo for CifradorFake {
    fn cifrar(&self, plaintext: &[u8], passphrase: &str) -> Result<Vec<u8>, ErrorAplicacion> {
        let pass_bytes = passphrase.as_bytes();
        let mut salida = Vec::with_capacity(4 + 4 + pass_bytes.len() + plaintext.len());
        salida.extend_from_slice(FAKE_MAGIC);
        salida.extend_from_slice(&(pass_bytes.len() as u32).to_le_bytes());
        salida.extend_from_slice(pass_bytes);
        for (i, &b) in plaintext.iter().enumerate() {
            let k = pass_bytes[i % pass_bytes.len()];
            salida.push(b ^ k);
        }
        Ok(salida)
    }

    fn descifrar(
        &self,
        datos_cifrados: &[u8],
        passphrase: &str,
    ) -> Result<Vec<u8>, ErrorAplicacion> {
        let err = || ErrorAplicacion::Validacion {
            campo: "archivo",
            mensaje: "Frase de paso incorrecta o archivo dañado".into(),
        };

        if datos_cifrados.len() < 8 || &datos_cifrados[..4] != FAKE_MAGIC {
            return Err(err());
        }

        let len = u32::from_le_bytes(datos_cifrados[4..8].try_into().map_err(|_| err())?) as usize;
        if datos_cifrados.len() < 8 + len {
            return Err(err());
        }

        let pass_guardada = &datos_cifrados[8..8 + len];
        if pass_guardada != passphrase.as_bytes() {
            return Err(err());
        }

        let payload = &datos_cifrados[8 + len..];
        let mut claro = Vec::with_capacity(payload.len());
        for (i, &b) in payload.iter().enumerate() {
            let k = pass_guardada[i % pass_guardada.len()];
            claro.push(b ^ k);
        }
        Ok(claro)
    }

    fn esta_cifrado(&self, datos: &[u8]) -> bool {
        datos.starts_with(FAKE_MAGIC)
    }
}

fn d(s: &str) -> Decimal {
    s.parse().expect("decimal válido")
}

fn ts(iso: &str) -> DateTime<Utc> {
    iso.parse().expect("timestamp válido")
}

fn fecha(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").expect("fecha válida")
}

fn evento_cuenta(
    id: u128,
    cuenta_id: u128,
    nombre: &str,
    moneda: CodigoMoneda,
    saldo: &str,
    iso: &str,
    dispositivo: &str,
) -> EventoLibro {
    EventoLibro::CuentaCreada(CuentaCreada {
        id: Uuid::from_u128(id),
        cuenta_id: Uuid::from_u128(cuenta_id),
        nombre: nombre.to_string(),
        tipo: TipoCuenta::Banco,
        moneda,
        saldo_inicial: d(saldo),
        fecha_contable: None,
        timestamp: ts(iso),
        dispositivo_origen: dispositivo.to_string(),
    })
}

fn evento_movimiento(
    id: u128,
    cuenta_id: u128,
    tipo: TipoMovimiento,
    monto: &str,
    moneda: CodigoMoneda,
    iso: &str,
    dispositivo: &str,
) -> EventoLibro {
    EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
        id: Uuid::from_u128(id),
        cuenta_id: Uuid::from_u128(cuenta_id),
        tipo,
        monto: Monto::nuevo(d(monto), moneda).unwrap(),
        categoria_id: "salario".to_string(),
        descripcion: "Movimiento prueba".to_string(),
        fecha: ts(iso).date_naive(),
        timestamp: ts(iso),
        dispositivo_origen: dispositivo.to_string(),
    })
}

#[test]
fn exportacion_en_claro_advertencia_y_orden_canonico_inv05() {
    let mut repo = RepositorioImportacionEnMemoria::default();
    let reloj = RelojFijo::desde_iso("2026-11-24T15:30:45Z");

    // Insertar eventos intencionalmente desordenados para verificar INV-05:
    // (timestamp, dispositivo_origen, id)
    let e_tarde = evento_movimiento(
        30,
        10,
        TipoMovimiento::Ingreso,
        "25.00",
        CodigoMoneda::USD,
        "2026-11-24T12:00:05Z",
        "disp-a",
    );
    let e_mismo_ts_disp_b = evento_movimiento(
        20,
        10,
        TipoMovimiento::Gasto,
        "10.00",
        CodigoMoneda::USD,
        "2026-11-24T12:00:00Z",
        "disp-b",
    );
    let e_mismo_ts_disp_a_id2 = evento_movimiento(
        2,
        10,
        TipoMovimiento::Ingreso,
        "5.00",
        CodigoMoneda::USD,
        "2026-11-24T12:00:00Z",
        "disp-a",
    );
    let e_mismo_ts_disp_a_id1 = evento_cuenta(
        1,
        10,
        "Billetera",
        CodigoMoneda::USD,
        "100.00",
        "2026-11-24T12:00:00Z",
        "disp-a",
    );

    repo.guardar_evento(&e_tarde).unwrap();
    repo.guardar_evento(&e_mismo_ts_disp_b).unwrap();
    repo.guardar_evento(&e_mismo_ts_disp_a_id2).unwrap();
    repo.guardar_evento(&e_mismo_ts_disp_a_id1).unwrap();

    let antes = repo.listar_eventos().unwrap();

    let res = ExportarLibroUseCase::nuevo(&repo, &reloj)
        .ejecutar(ConfigurarExportacionDto {
            frase_de_paso: None,
        })
        .unwrap();

    assert!(!res.cifrado);
    assert_eq!(res.formato_version, FORMATO_EXPORTACION_V1);
    assert_eq!(res.cantidad_eventos, 4);
    assert_eq!(res.fecha_exportacion, "2026-11-24T15:30:45Z");
    assert!(res.advertencia.is_some());
    assert!(res.advertencia.as_deref().unwrap().contains("sin cifrado"));

    // Libro permanece inalterado tras exportar
    assert_eq!(repo.listar_eventos().unwrap(), antes);

    let ndjson = String::from_utf8(res.bytes).unwrap();
    assert!(!ndjson.contains("token"));
    assert!(!ndjson.contains("frase_de_paso"));

    let lineas: Vec<&str> = ndjson.strip_suffix('\n').unwrap().split('\n').collect();
    assert_eq!(lineas.len(), 5);
    assert_eq!(lineas[0], "CC_EXPORT_V1|2026-11-24T15:30:45Z|4");

    let mut ids_en_archivo = Vec::new();
    for linea in &lineas[1..] {
        let ev: EventoLibro = serde_json::from_str(linea).unwrap();
        ids_en_archivo.push(ev.id());
    }
    assert_eq!(
        ids_en_archivo,
        vec![
            Uuid::from_u128(1),
            Uuid::from_u128(2),
            Uuid::from_u128(20),
            Uuid::from_u128(30),
        ]
    );

    // Validación de exportación cifrada sin motor o con frase vacía
    let err_vacia = ExportarLibroUseCase::nuevo(&repo, &reloj)
        .con_cifrador(&CifradorFake)
        .ejecutar(ConfigurarExportacionDto {
            frase_de_paso: Some("   ".into()),
        })
        .unwrap_err();
    assert_eq!(err_vacia.campo(), "frase_de_paso");

    let err_sin_motor = ExportarLibroUseCase::nuevo(&repo, &reloj)
        .ejecutar(ConfigurarExportacionDto {
            frase_de_paso: Some("secreto123".into()),
        })
        .unwrap_err();
    assert_eq!(err_sin_motor.campo(), "cifrador");
    assert_eq!(
        err_sin_motor.a_dto().mensaje,
        "No hay motor de cifrado configurado."
    );
}

#[test]
fn cifrado_y_errores_literales_al_importar() {
    let mut origen = RepositorioImportacionEnMemoria::default();
    let reloj = RelojFijo::desde_iso("2026-11-24T12:00:00Z");
    origen
        .guardar_evento(&evento_cuenta(
            1,
            10,
            "Principal",
            CodigoMoneda::USD,
            "500.00",
            "2026-11-24T10:00:00Z",
            "pc",
        ))
        .unwrap();

    let cifrador = CifradorFake;
    let exportado = ExportarLibroUseCase::nuevo(&origen, &reloj)
        .con_cifrador(&cifrador)
        .ejecutar(ConfigurarExportacionDto {
            frase_de_paso: Some("ClaveFuerte!2026".into()),
        })
        .unwrap();

    assert!(exportado.cifrado);
    assert!(exportado.advertencia.is_none());
    assert!(exportado.bytes.starts_with(b"CCBK"));

    let mut destino = RepositorioImportacionEnMemoria::default();

    // 1. Sin frase de paso
    let err_sin_frase = ImportarLibroUseCase::nuevo(&mut destino)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: exportado.bytes.clone(),
            frase_de_paso: None,
        })
        .unwrap_err();
    assert_eq!(
        err_sin_frase.a_dto().mensaje,
        "El archivo está cifrado. Ingresa la frase de paso para descifrarlo."
    );

    // 2. Frase incorrecta -> mensaje literal exacto vía ErrorAplicacion::Validacion
    let err_incorrecta = ImportarLibroUseCase::nuevo(&mut destino)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: exportado.bytes.clone(),
            frase_de_paso: Some("clave-equivocada".into()),
        })
        .unwrap_err();
    assert!(matches!(err_incorrecta, ErrorAplicacion::Validacion { .. }));
    assert_eq!(
        err_incorrecta.a_dto().mensaje,
        "Frase de paso incorrecta o archivo dañado"
    );

    // 3. Frase en blanco -> mismo mensaje literal exacto
    let err_blanca = ImportarLibroUseCase::nuevo(&mut destino)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: exportado.bytes.clone(),
            frase_de_paso: Some("   ".into()),
        })
        .unwrap_err();
    assert_eq!(
        err_blanca.a_dto().mensaje,
        "Frase de paso incorrecta o archivo dañado"
    );

    // 4. Magic bytes alterados (XCBK...) -> mismo mensaje literal exacto
    let mut alterado = exportado.bytes.clone();
    alterado[0] = b'X';
    let err_magic = ImportarLibroUseCase::nuevo(&mut destino)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: alterado,
            frase_de_paso: Some("ClaveFuerte!2026".into()),
        })
        .unwrap_err();
    assert_eq!(
        err_magic.a_dto().mensaje,
        "Frase de paso incorrecta o archivo dañado"
    );
    assert!(destino.listar_eventos().unwrap().is_empty());

    // 5. Frase correcta -> importación exitosa
    let ok = ImportarLibroUseCase::nuevo(&mut destino)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: exportado.bytes,
            frase_de_paso: Some("ClaveFuerte!2026".into()),
        })
        .unwrap();
    assert_eq!(ok.nuevos, 1);
    assert_eq!(ok.repetidos, 0);
    assert!(ok.rechazados.is_empty());
}

#[test]
fn idempotencia_en_dos_pasadas() {
    let mut origen = RepositorioImportacionEnMemoria::default();
    let reloj = RelojFijo::desde_iso("2026-11-24T12:00:00Z");

    origen
        .guardar_evento(&evento_cuenta(
            1,
            10,
            "Banco USD",
            CodigoMoneda::USD,
            "1000.00",
            "2026-11-20T09:00:00Z",
            "pc",
        ))
        .unwrap();
    origen
        .guardar_evento(&evento_movimiento(
            2,
            10,
            TipoMovimiento::Ingreso,
            "250.00",
            CodigoMoneda::USD,
            "2026-11-21T09:00:00Z",
            "pc",
        ))
        .unwrap();
    origen
        .guardar_evento(&evento_movimiento(
            3,
            10,
            TipoMovimiento::Gasto,
            "50.00",
            CodigoMoneda::USD,
            "2026-11-22T09:00:00Z",
            "pc",
        ))
        .unwrap();

    let exportado = ExportarLibroUseCase::nuevo(&origen, &reloj)
        .ejecutar(ConfigurarExportacionDto {
            frase_de_paso: None,
        })
        .unwrap();

    let mut destino = RepositorioImportacionEnMemoria::default();

    let r1 = ImportarLibroUseCase::nuevo(&mut destino)
        .ejecutar(ImportarLibroDto {
            bytes: exportado.bytes.clone(),
            frase_de_paso: None,
        })
        .unwrap();
    assert_eq!(r1.nuevos, 3);
    assert_eq!(r1.repetidos, 0);
    assert!(r1.rechazados.is_empty());
    assert_eq!(r1.mensaje_resumen, "3 nuevos, 0 ya existían");

    let r2 = ImportarLibroUseCase::nuevo(&mut destino)
        .ejecutar(ImportarLibroDto {
            bytes: exportado.bytes,
            frase_de_paso: None,
        })
        .unwrap();
    assert_eq!(r2.nuevos, 0);
    assert_eq!(r2.repetidos, 3);
    assert!(r2.rechazados.is_empty());
    assert_eq!(r2.mensaje_resumen, "0 nuevos, 3 ya existían");

    assert_eq!(destino.listar_eventos().unwrap().len(), 3);
}

#[test]
fn respaldo_antiguo_parcial_esc_04_preserva_eventos_locales_posteriores() {
    let reloj = RelojFijo::desde_iso("2026-11-24T12:00:00Z");

    let e1_comun = evento_cuenta(
        101,
        500,
        "Ahorros",
        CodigoMoneda::USD,
        "100.00",
        "2026-11-01T10:00:00Z",
        "disp-a",
    );
    let e2_solo_en_respaldo = evento_movimiento(
        102,
        500,
        TipoMovimiento::Ingreso,
        "40.00",
        CodigoMoneda::USD,
        "2026-11-02T10:00:00Z",
        "disp-a",
    );
    let e3_local_posterior = evento_movimiento(
        103,
        500,
        TipoMovimiento::Ingreso,
        "80.00",
        CodigoMoneda::USD,
        "2026-11-10T10:00:00Z",
        "disp-b",
    );
    let e4_local_posterior = evento_movimiento(
        104,
        500,
        TipoMovimiento::Gasto,
        "20.00",
        CodigoMoneda::USD,
        "2026-11-12T10:00:00Z",
        "disp-b",
    );

    let mut repo_respaldo = RepositorioImportacionEnMemoria::default();
    repo_respaldo.guardar_evento(&e1_comun).unwrap();
    repo_respaldo.guardar_evento(&e2_solo_en_respaldo).unwrap();

    let backup = ExportarLibroUseCase::nuevo(&repo_respaldo, &reloj)
        .ejecutar(ConfigurarExportacionDto {
            frase_de_paso: None,
        })
        .unwrap();

    let mut repo_local = RepositorioImportacionEnMemoria::default();
    repo_local.guardar_evento(&e1_comun).unwrap();
    repo_local.guardar_evento(&e3_local_posterior).unwrap();
    repo_local.guardar_evento(&e4_local_posterior).unwrap();

    let resumen = ImportarLibroUseCase::nuevo(&mut repo_local)
        .ejecutar(ImportarLibroDto {
            bytes: backup.bytes,
            frase_de_paso: None,
        })
        .unwrap();

    assert_eq!(resumen.nuevos, 1);
    assert_eq!(resumen.repetidos, 1);
    assert!(resumen.rechazados.is_empty());
    assert_eq!(resumen.mensaje_resumen, "1 nuevos, 1 ya existían");

    let eventos_finales = repo_local.listar_eventos().unwrap();
    assert_eq!(eventos_finales.len(), 4);
    assert!(eventos_finales.contains(&e1_comun));
    assert!(eventos_finales.contains(&e2_solo_en_respaldo));
    assert!(eventos_finales.contains(&e3_local_posterior));
    assert!(eventos_finales.contains(&e4_local_posterior));

    let patrimonio = ConsultarPatrimonioUseCase::nuevo(&repo_local)
        .con_reloj(&reloj)
        .ejecutar(Some(fecha("2026-11-24")))
        .unwrap();
    // 100 + 40 + 80 - 20 = 200.00
    assert_eq!(patrimonio.total_consolidado, Some(d("200.00")));
}

#[test]
fn restauracion_en_frio_esc_03_libro_completo_y_paridad_patrimonio() {
    let _guard = LOCK_MONEDAS.lock().unwrap();
    dominio::moneda::limpiar_monedas_personalizadas();

    let mut origen = RepositorioImportacionEnMemoria::default();
    let reloj = RelojFijo::desde_iso("2026-11-24T12:00:00Z");
    let ids = GeneradorIdsSecuencial::default();

    // 1. Moneda personalizada BTC (8 decimales)
    GestionarMonedasUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .crear(CrearMonedaDto {
            codigo: "BTC".into(),
            nombre: "Bitcoin".into(),
            simbolo: "₿".into(),
            decimales: 8,
        })
        .unwrap();

    // 2. Múltiples cuentas (USD, VES, BTC)
    let cuenta_usd = CrearCuentaUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .ejecutar(CrearCuentaCmd {
            nombre: "Efectivo USD".into(),
            tipo: "efectivo".into(),
            moneda: "USD".into(),
            saldo_inicial: d("100.00"),
        })
        .unwrap();

    let cuenta_ves = CrearCuentaUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .ejecutar(CrearCuentaCmd {
            nombre: "Banco VES".into(),
            tipo: "banco".into(),
            moneda: "VES".into(),
            saldo_inicial: d("5000.00"),
        })
        .unwrap();

    let cuenta_btc = CrearCuentaUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .ejecutar(CrearCuentaCmd {
            nombre: "Wallet BTC".into(),
            tipo: "billetera_digital".into(),
            moneda: "BTC".into(),
            saldo_inicial: d("0.50000000"),
        })
        .unwrap();

    // 3. Categoría personalizada + movimientos + corrección (incluyendo cambio de fecha)
    let cat = CrearCategoriaUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .ejecutar(CrearCategoriaCmd {
            nombre: "Consultoría".into(),
            tipo: "ingreso".into(),
        })
        .unwrap();

    let mov_usd = RegistrarMovimientoUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta_usd.id.clone(),
            tipo_movimiento: "Ingreso".into(),
            monto: d("150.00"),
            moneda: "USD".into(),
            categoria_id: cat.id,
            descripcion: "Pago cliente".into(),
            fecha: fecha("2026-11-20"),
        })
        .unwrap();

    CorregirMovimientoUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .ejecutar(CorregirMovimientoCmd {
            cuenta_id: cuenta_usd.id.clone(),
            movimiento_original_id: mov_usd.id,
            nuevo_monto: d("200.00"),
            nueva_categoria_id: None,
            nueva_descripcion: Some("Pago cliente ajustado".into()),
            nueva_fecha: Some(fecha("2026-11-22")),
        })
        .unwrap();

    // 4. GastoDeGrupoAplicado en cuenta USD
    origen
        .guardar_evento(&EventoLibro::GastoDeGrupoAplicado(GastoDeGrupoAplicado {
            id: ids.nuevo_id(),
            evento_servidor_id: "srv-cuota-1".into(),
            grupo_id: "grp-viaje".into(),
            gasto_id: "gasto-cena".into(),
            cuenta_id: Uuid::parse_str(&cuenta_usd.id).unwrap(),
            monto: Monto::nuevo(d("25.00"), CodigoMoneda::USD).unwrap(),
            descripcion: "Cena compartida".into(),
            fecha: fecha("2026-11-23"),
            incluye_redondeo: false,
            categoria_id: None,
            timestamp: ts("2026-11-24T12:00:00Z"),
            dispositivo_origen: "disp-origen".into(),
        }))
        .unwrap();

    // Movimientos en BTC y VES
    RegistrarMovimientoUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta_btc.id,
            tipo_movimiento: "Gasto".into(),
            monto: d("0.12500000"),
            moneda: "BTC".into(),
            categoria_id: "cat-otros".into(),
            descripcion: "Compra hardware".into(),
            fecha: fecha("2026-11-21"),
        })
        .unwrap();

    RegistrarMovimientoUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta_ves.id,
            tipo_movimiento: "Gasto".into(),
            monto: d("1000.00"),
            moneda: "VES".into(),
            categoria_id: "cat-alim".into(),
            descripcion: "Mercado".into(),
            fecha: fecha("2026-11-21"),
        })
        .unwrap();

    // 5. Tasas de cambio + tasa anulada + cambio de moneda base
    let tasa_erronea = RegistrarTasaUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .ejecutar(RegistrarTasaDto {
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: d("999.00"),
            fecha: fecha("2026-11-22"),
            fuente: "Erronea".into(),
        })
        .unwrap();

    EliminarTasaUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .ejecutar(EliminarTasaDto {
            tasa_id: tasa_erronea.id,
        })
        .unwrap();

    RegistrarTasaUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .ejecutar(RegistrarTasaDto {
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: d("40.00"),
            fecha: fecha("2026-11-23"),
            fuente: "BCV".into(),
        })
        .unwrap();

    RegistrarTasaUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .ejecutar(RegistrarTasaDto {
            moneda_origen: "BTC".into(),
            moneda_destino: "USD".into(),
            valor: d("80000.00"),
            fecha: fecha("2026-11-23"),
            fuente: "Exchange".into(),
        })
        .unwrap();

    GestionarMonedaBaseUseCase::nuevo(&mut origen, &reloj, &ids, "disp-origen")
        .cambiar(CambiarMonedaBaseDto {
            nueva_moneda_base: "USD".into(),
        })
        .unwrap();

    let patrimonio_origen = ConsultarPatrimonioUseCase::nuevo(&origen)
        .con_reloj(&reloj)
        .ejecutar(Some(fecha("2026-11-24")))
        .unwrap();

    // Exportar cifrado y simular arranque en frío limpiando el registro en memoria de dominio
    let cifrador = CifradorFake;
    let exportado = ExportarLibroUseCase::nuevo(&origen, &reloj)
        .con_cifrador(&cifrador)
        .ejecutar(ConfigurarExportacionDto {
            frase_de_paso: Some("RespaldoFrio!2026".into()),
        })
        .unwrap();

    dominio::moneda::limpiar_monedas_personalizadas();
    assert!(dominio::moneda::buscar_moneda_personalizada("BTC").is_none());

    // Importar en repositorio vacío
    let mut destino = RepositorioImportacionEnMemoria::default();
    let resumen = ImportarLibroUseCase::nuevo(&mut destino)
        .con_cifrador(&cifrador)
        .ejecutar(ImportarLibroDto {
            bytes: exportado.bytes,
            frase_de_paso: Some("RespaldoFrio!2026".into()),
        })
        .unwrap();

    assert_eq!(resumen.nuevos, exportado.cantidad_eventos);
    assert_eq!(resumen.repetidos, 0);
    assert!(resumen.rechazados.is_empty());

    // Verificar registro post-commit de moneda personalizada BTC
    assert_eq!(
        dominio::moneda::buscar_moneda_personalizada("BTC"),
        Some(("₿".to_string(), 8))
    );

    let patrimonio_destino = ConsultarPatrimonioUseCase::nuevo(&destino)
        .con_reloj(&reloj)
        .ejecutar(Some(fecha("2026-11-24")))
        .unwrap();

    assert_eq!(
        patrimonio_destino.moneda_base,
        patrimonio_origen.moneda_base
    );
    assert_eq!(
        patrimonio_destino.total_consolidado,
        patrimonio_origen.total_consolidado
    );
    assert_eq!(
        patrimonio_destino.total_consolidado_formateado,
        patrimonio_origen.total_consolidado_formateado
    );
    // USD: 100 + 200 - 25 = 275.00
    // VES: (5000 - 1000) / 40 = 100.00 USD
    // BTC: (0.5 - 0.125) * 80000 = 0.375 * 80000 = 30000.00 USD
    // Total: 30375.00 USD
    assert_eq!(patrimonio_destino.total_consolidado, Some(d("30375.00")));

    assert_eq!(
        patrimonio_destino.cuentas.len(),
        patrimonio_origen.cuentas.len()
    );
    for (c_dest, c_orig) in patrimonio_destino
        .cuentas
        .iter()
        .zip(patrimonio_origen.cuentas.iter())
    {
        assert_eq!(c_dest.cuenta_id, c_orig.cuenta_id);
        assert_eq!(c_dest.saldo, c_orig.saldo);
        assert_eq!(c_dest.saldo_formateado, c_orig.saldo_formateado);
    }

    assert_eq!(
        patrimonio_destino.subtotales.len(),
        patrimonio_origen.subtotales.len()
    );
    for (s_dest, s_orig) in patrimonio_destino
        .subtotales
        .iter()
        .zip(patrimonio_origen.subtotales.iter())
    {
        assert_eq!(s_dest.moneda, s_orig.moneda);
        assert_eq!(s_dest.total, s_orig.total);
    }
}

#[test]
fn colision_maliciosa_rf_int_02_rechaza_sin_sobrescribir() {
    let reloj = RelojFijo::desde_iso("2026-11-24T12:00:00Z");

    let cuenta = evento_cuenta(
        1,
        10,
        "Cuenta Local",
        CodigoMoneda::USD,
        "200.00",
        "2026-11-20T10:00:00Z",
        "disp-local",
    );
    let mov_original = evento_movimiento(
        99,
        10,
        TipoMovimiento::Ingreso,
        "100.00",
        CodigoMoneda::USD,
        "2026-11-21T10:00:00Z",
        "disp-local",
    );

    let mut repo_local = RepositorioImportacionEnMemoria::default();
    repo_local.guardar_evento(&cuenta).unwrap();
    repo_local.guardar_evento(&mov_original).unwrap();

    // Archivo atacante reutiliza UUID 99 pero altera el monto a 9999.00, y añade evento 100 válido
    let mut repo_atacante = RepositorioImportacionEnMemoria::default();
    repo_atacante.guardar_evento(&cuenta).unwrap();
    repo_atacante
        .guardar_evento(&evento_movimiento(
            99,
            10,
            TipoMovimiento::Ingreso,
            "9999.00",
            CodigoMoneda::USD,
            "2026-11-21T10:00:00Z",
            "disp-local",
        ))
        .unwrap();
    let mov_valido_nuevo = evento_movimiento(
        100,
        10,
        TipoMovimiento::Gasto,
        "15.00",
        CodigoMoneda::USD,
        "2026-11-22T10:00:00Z",
        "disp-remoto",
    );
    repo_atacante.guardar_evento(&mov_valido_nuevo).unwrap();

    let backup_colision = ExportarLibroUseCase::nuevo(&repo_atacante, &reloj)
        .ejecutar(ConfigurarExportacionDto {
            frase_de_paso: None,
        })
        .unwrap();

    let resumen = ImportarLibroUseCase::nuevo(&mut repo_local)
        .ejecutar(ImportarLibroDto {
            bytes: backup_colision.bytes,
            frase_de_paso: None,
        })
        .unwrap();

    assert_eq!(resumen.nuevos, 1);
    assert_eq!(resumen.repetidos, 1);
    assert_eq!(resumen.rechazados.len(), 1);
    assert_eq!(resumen.rechazados[0].id, Uuid::from_u128(99).to_string());
    assert_eq!(
        resumen.mensaje_resumen,
        "1 nuevos, 1 ya existían, 1 rechazados por colisión"
    );

    // El evento original 99 permanece intacto en el repositorio local
    let eventos_locales = repo_local.listar_eventos().unwrap();
    assert_eq!(eventos_locales.len(), 3);
    assert!(eventos_locales.contains(&mov_original));
    assert!(eventos_locales.contains(&mov_valido_nuevo));
}

#[test]
fn corrupcion_y_truncamiento_ndjson_es_atomico_con_cero_inserciones() {
    let reloj = RelojFijo::desde_iso("2026-11-24T12:00:00Z");

    let mut origen = RepositorioImportacionEnMemoria::default();
    let ev1 = evento_cuenta(
        1,
        10,
        "Base",
        CodigoMoneda::USD,
        "50.00",
        "2026-11-20T10:00:00Z",
        "pc",
    );
    let ev2 = evento_movimiento(
        2,
        10,
        TipoMovimiento::Ingreso,
        "25.00",
        CodigoMoneda::USD,
        "2026-11-21T10:00:00Z",
        "pc",
    );
    origen.guardar_evento(&ev1).unwrap();
    origen.guardar_evento(&ev2).unwrap();

    let valido = String::from_utf8(
        ExportarLibroUseCase::nuevo(&origen, &reloj)
            .ejecutar(ConfigurarExportacionDto {
                frase_de_paso: None,
            })
            .unwrap()
            .bytes,
    )
    .unwrap();
    let lineas: Vec<&str> = valido.strip_suffix('\n').unwrap().split('\n').collect();
    assert_eq!(lineas.len(), 3);

    let mut destino = RepositorioImportacionEnMemoria::default();
    let existente = evento_cuenta(
        50,
        60,
        "Existente",
        CodigoMoneda::USD,
        "10.00",
        "2026-11-19T10:00:00Z",
        "pc",
    );
    destino.guardar_evento(&existente).unwrap();

    let casos_corruptos: Vec<(&str, Vec<u8>)> = vec![
        ("vacío", b"".to_vec()),
        (
            "línea truncada",
            format!(
                "{}\n{}\n{{\"tipo_evento\":\"Movimiento",
                lineas[0], lineas[1]
            )
            .into_bytes(),
        ),
        (
            "conteo alterado en cabecera",
            format!(
                "CC_EXPORT_V1|2026-11-24T12:00:00Z|5\n{}\n{}\n",
                lineas[1], lineas[2]
            )
            .into_bytes(),
        ),
        (
            "línea vacía intermedia",
            format!("{}\n{}\n\n{}\n", lineas[0], lineas[1], lineas[2]).into_bytes(),
        ),
        (
            "doble salto final",
            format!("{}\n{}\n{}\n\n", lineas[0], lineas[1], lineas[2]).into_bytes(),
        ),
        (
            "versión futura no soportada",
            format!(
                "CC_EXPORT_V99|2026-11-24T12:00:00Z|2\n{}\n{}\n",
                lineas[1], lineas[2]
            )
            .into_bytes(),
        ),
        (
            "fecha inválida en cabecera",
            format!("CC_EXPORT_V1|no-es-fecha|2\n{}\n{}\n", lineas[1], lineas[2]).into_bytes(),
        ),
        ("bytes no UTF-8", vec![0xFF, 0xFE, 0x00, 0x80]),
    ];

    for (nombre_caso, payload) in casos_corruptos {
        let res = ImportarLibroUseCase::nuevo(&mut destino).ejecutar(ImportarLibroDto {
            bytes: payload,
            frase_de_paso: None,
        });
        assert!(
            res.is_err(),
            "El caso '{}' debió fallar en validación previa",
            nombre_caso
        );
        assert_eq!(
            destino.listar_eventos().unwrap(),
            vec![existente.clone()],
            "El caso '{}' no debió mutar el repositorio",
            nombre_caso
        );
    }

    // Verificar mensaje específico de versión futura
    let err_v99 = ImportarLibroUseCase::nuevo(&mut destino)
        .ejecutar(ImportarLibroDto {
            bytes: b"CC_EXPORT_V99|2026-11-24T12:00:00Z|0\n".to_vec(),
            frase_de_paso: None,
        })
        .unwrap_err();
    assert_eq!(
        err_v99.a_dto().mensaje,
        "Versión de formato de respaldo no soportada: CC_EXPORT_V99"
    );

    // Verificar que CRLF (\r\n) y libro vacío (0 eventos) se aceptan correctamente
    let respaldo_vacio_crlf = b"CC_EXPORT_V1|2026-11-24T12:00:00Z|0\r\n".to_vec();
    let res_vacio = ImportarLibroUseCase::nuevo(&mut destino)
        .ejecutar(ImportarLibroDto {
            bytes: respaldo_vacio_crlf,
            frase_de_paso: None,
        })
        .unwrap();
    assert_eq!(res_vacio.nuevos, 0);
    assert_eq!(res_vacio.repetidos, 0);
    assert!(res_vacio.rechazados.is_empty());
}
