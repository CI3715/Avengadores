use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use aplicacion::{
    casos_de_uso::{
        AplicarCuotaDeGrupoDto, AplicarCuotaDeGrupoUseCase, ConsultarPatrimonioUseCase,
        CorregirMovimientoCmd, CorregirMovimientoUseCase, CrearCuentaCmd, CrearCuentaUseCase,
        EliminarTasaUseCase, ExportarLibroUseCase, GestionarMonedaBaseUseCase,
        GestionarMonedasUseCase, RegistrarMovimientoCmd, RegistrarMovimientoUseCase,
        RegistrarTasaUseCase,
    },
    dtos::{
        CambiarMonedaBaseDto, ConfigurarExportacionDto, CrearMonedaDto, EliminarTasaDto,
        PatrimonioDto, RegistrarTasaDto,
    },
    puertos::{GeneradorId, Reloj, RepositorioLibro},
};
use chrono::{DateTime, NaiveDate, Utc};
use dominio::{catalogo_categorias_base, TipoCategoria};
use infraestructura::RepositorioSqlite;
use rust_decimal::Decimal;
use serde_json::Value;
use uuid::Uuid;

static LOCK_MONEDAS: Mutex<()> = Mutex::new(());

struct ArchivoTemporal {
    ruta: PathBuf,
}

impl ArchivoTemporal {
    fn nuevo(nombre: &str) -> Self {
        let ruta = std::env::temp_dir().join(format!("cc_audit_{}_{}", Uuid::new_v4(), nombre));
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

struct RelojConfigurable {
    actual: Mutex<DateTime<Utc>>,
}

impl RelojConfigurable {
    fn desde_iso(iso: &str) -> Self {
        Self {
            actual: Mutex::new(iso.parse().expect("timestamp ISO válido")),
        }
    }

    fn establecer(&self, iso: &str) {
        *self.actual.lock().unwrap() = iso.parse().expect("timestamp ISO válido");
    }
}

impl Reloj for RelojConfigurable {
    fn ahora(&self) -> DateTime<Utc> {
        let mut guard = self.actual.lock().unwrap();
        let actual = *guard;
        *guard = actual + chrono::Duration::seconds(1);
        actual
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
    Decimal::from_str(s).expect("decimal válido")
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

fn ejecutar_auditoria_python(ruta_ndjson: &Path, fecha_corte: NaiveDate) -> Value {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("scripts")
        .join("auditoria_exportacion.py");
    assert!(
        script.exists(),
        "No existe el script de auditoría en {}",
        script.display()
    );

    let fecha_str = fecha_corte.format("%Y-%m-%d").to_string();
    let candidatos: [(&str, &[&str]); 4] = [
        ("python", &[]),
        ("python3", &[]),
        ("py", &["-3"]),
        ("py", &[]),
    ];

    let mut ultimo_error = None;
    for (bin, prefijo) in candidatos {
        let mut cmd = Command::new(bin);
        for arg in prefijo {
            cmd.arg(arg);
        }
        cmd.arg(&script)
            .arg(ruta_ndjson)
            .arg("--fecha")
            .arg(&fecha_str)
            .arg("--json");

        match cmd.output() {
            Ok(out) => {
                assert!(
                    out.status.success(),
                    "El script Python ({bin}) falló con estado {:?}.\nstdout: {}\nstderr: {}",
                    out.status.code(),
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                );
                let json: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
                    panic!(
                        "Salida JSON inválida de {bin}: {e}\nstdout: {}",
                        String::from_utf8_lossy(&out.stdout)
                    )
                });
                return json;
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {
                ultimo_error = Some(format!("{bin}: {e}"));
                continue;
            }
            Err(e) => {
                panic!("Error ejecutando {bin}: {e}");
            }
        }
    }

    panic!(
        "No se encontró un intérprete Python disponible (python/python3/py): {:?}",
        ultimo_error
    );
}

fn verificar_paridad_rust_python(
    patrimonio_rust: &PatrimonioDto,
    json_py: &Value,
    cantidad_eventos_esperada: usize,
    fecha_corte: NaiveDate,
) {
    assert_eq!(json_py["formato_version"].as_str(), Some("CC_EXPORT_V1"));
    assert_eq!(
        json_py["cantidad_eventos"].as_u64(),
        Some(cantidad_eventos_esperada as u64)
    );
    assert_eq!(
        json_py["fecha_corte"].as_str(),
        Some(fecha_corte.format("%Y-%m-%d").to_string().as_str())
    );
    assert_eq!(
        json_py["moneda_base"].as_str(),
        Some(patrimonio_rust.moneda_base.as_str())
    );

    let cuentas_py = json_py["cuentas"].as_array().expect("array cuentas");
    assert_eq!(cuentas_py.len(), patrimonio_rust.cuentas.len());
    for (r, p) in patrimonio_rust.cuentas.iter().zip(cuentas_py.iter()) {
        assert_eq!(p["cuenta_id"].as_str(), Some(r.cuenta_id.as_str()));
        assert_eq!(p["nombre"].as_str(), Some(r.nombre.as_str()));
        assert_eq!(p["moneda"].as_str(), Some(r.moneda.as_str()));
        let saldo_py = dec(p["saldo"].as_str().expect("saldo string"));
        assert_eq!(
            saldo_py, r.saldo,
            "Desajuste de saldo en cuenta {}",
            r.nombre
        );
    }

    let subtotales_py = json_py["subtotales"].as_array().expect("array subtotales");
    assert_eq!(subtotales_py.len(), patrimonio_rust.subtotales.len());
    for (r, p) in patrimonio_rust.subtotales.iter().zip(subtotales_py.iter()) {
        assert_eq!(p["moneda"].as_str(), Some(r.moneda.as_str()));
        let total_py = dec(p["total"].as_str().expect("total string"));
        assert_eq!(
            total_py, r.total,
            "Desajuste de subtotal en moneda {}",
            r.moneda
        );
    }

    match patrimonio_rust.total_consolidado {
        Some(total_rust) => {
            let total_py_str = json_py["total_consolidado"]
                .as_str()
                .expect("total_consolidado string cuando no faltan tasas");
            assert_eq!(dec(total_py_str), total_rust);
            assert_eq!(json_py["tasas_faltantes"].as_array().unwrap().len(), 0);
            assert!(patrimonio_rust.tasas_faltantes.is_none());
        }
        None => {
            assert!(
                json_py["total_consolidado"].is_null(),
                "total_consolidado en Python debe ser null cuando faltan tasas"
            );
            let faltantes_rust = patrimonio_rust
                .tasas_faltantes
                .as_ref()
                .expect("tasas_faltantes en Rust");
            let faltantes_py = json_py["tasas_faltantes"]
                .as_array()
                .expect("array tasas_faltantes");
            assert_eq!(faltantes_py.len(), faltantes_rust.len());
            for (r, p) in faltantes_rust.iter().zip(faltantes_py.iter()) {
                assert_eq!(p["moneda_origen"].as_str(), Some(r.moneda_origen.as_str()));
                assert_eq!(
                    p["moneda_destino"].as_str(),
                    Some(r.moneda_destino.as_str())
                );
            }
        }
    }
}

#[test]
fn paridad_exacta_rust_vs_python_en_libro_complejo_y_tasas_faltantes() {
    let _guard = LOCK_MONEDAS.lock().unwrap();
    dominio::limpiar_monedas_personalizadas();

    let db_path = ArchivoTemporal::nuevo("auditoria_compleja.db");
    let ndjson_path = ArchivoTemporal::nuevo("auditoria_compleja.ndjson");

    let reloj = RelojConfigurable::desde_iso("2026-11-10T09:00:00Z");
    let gen = GeneradorIdsFijo::con_semilla(9000);

    let mut repo = RepositorioSqlite::abrir_en_archivo(&db_path.ruta).expect("abrir SQLite");

    // 1. Moneda personalizada (BTC con 8 decimales)
    GestionarMonedasUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .crear(CrearMonedaDto {
            codigo: "BTC".into(),
            nombre: "Bitcoin".into(),
            simbolo: "₿".into(),
            decimales: 8,
        })
        .expect("crear BTC");

    // 2. Cuentas en USD, VES, EUR y BTC
    let cta_usd = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(CrearCuentaCmd {
            nombre: "Banco USD".into(),
            tipo: "banco".into(),
            moneda: "USD".into(),
            saldo_inicial: dec("1000.00"),
        })
        .expect("cuenta USD");

    let cta_ves = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(CrearCuentaCmd {
            nombre: "Efectivo VES".into(),
            tipo: "efectivo".into(),
            moneda: "VES".into(),
            saldo_inicial: dec("500.00"),
        })
        .expect("cuenta VES");

    let cta_eur = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(CrearCuentaCmd {
            nombre: "Ahorro EUR".into(),
            tipo: "banco".into(),
            moneda: "EUR".into(),
            saldo_inicial: dec("200.00"),
        })
        .expect("cuenta EUR");

    let cta_btc = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(CrearCuentaCmd {
            nombre: "Wallet BTC".into(),
            tipo: "billetera_digital".into(),
            moneda: "BTC".into(),
            saldo_inicial: dec("0.50000000"),
        })
        .expect("cuenta BTC");

    // Avanzar reloj al 2026-11-24 para registrar movimientos y tasas hasta esa fecha
    reloj.establecer("2026-11-24T09:00:00Z");

    let cat_ing = categoria_por_tipo(TipoCategoria::Ingreso);
    let cat_gas = categoria_por_tipo(TipoCategoria::Gasto);

    // 3. Ingresos, gastos y correcciones con cambio de monto y nueva_fecha
    RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cta_usd.id.clone(),
            tipo_movimiento: "Ingreso".into(),
            monto: dec("250.50"),
            moneda: "USD".into(),
            categoria_id: cat_ing.clone(),
            descripcion: "Consultoría".into(),
            fecha: fecha(2026, 11, 10),
        })
        .expect("ingreso USD");

    let gasto_usd = RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cta_usd.id.clone(),
            tipo_movimiento: "Gasto".into(),
            monto: dec("100.00"),
            moneda: "USD".into(),
            categoria_id: cat_gas.clone(),
            descripcion: "Insumos".into(),
            fecha: fecha(2026, 11, 11),
        })
        .expect("gasto USD");

    let reloj_28 = RelojConfigurable::desde_iso("2026-11-28T12:00:00Z");
    CorregirMovimientoUseCase::nuevo(&mut repo, &reloj_28, &gen, "pc-audit")
        .ejecutar(CorregirMovimientoCmd {
            cuenta_id: cta_usd.id.clone(),
            movimiento_original_id: gasto_usd.id,
            nuevo_monto: dec("75.25"),
            nueva_categoria_id: None,
            nueva_descripcion: Some("Insumos corregidos".into()),
            nueva_fecha: Some(fecha(2026, 11, 13)),
        })
        .expect("corregir gasto USD");

    // Movimiento VES cuya fecha se mueve al 2026-11-28 (después de fecha_corte 2026-11-24)
    let gasto_ves_diferido = RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cta_ves.id.clone(),
            tipo_movimiento: "Gasto".into(),
            monto: dec("100.00"),
            moneda: "VES".into(),
            categoria_id: cat_gas.clone(),
            descripcion: "Servicio diferido".into(),
            fecha: fecha(2026, 11, 12),
        })
        .expect("gasto VES");

    let reloj_28 = RelojConfigurable::desde_iso("2026-11-28T12:00:00Z");
    CorregirMovimientoUseCase::nuevo(&mut repo, &reloj_28, &gen, "pc-audit")
        .ejecutar(CorregirMovimientoCmd {
            cuenta_id: cta_ves.id.clone(),
            movimiento_original_id: gasto_ves_diferido.id,
            nuevo_monto: dec("120.00"),
            nueva_categoria_id: None,
            nueva_descripcion: None,
            nueva_fecha: Some(fecha(2026, 11, 28)),
        })
        .expect("mover gasto VES a 2026-11-28");

    RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cta_ves.id.clone(),
            tipo_movimiento: "Ingreso".into(),
            monto: dec("600.00"),
            moneda: "VES".into(),
            categoria_id: cat_ing,
            descripcion: "Reembolso VES".into(),
            fecha: fecha(2026, 11, 15),
        })
        .expect("ingreso VES");

    RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cta_eur.id.clone(),
            tipo_movimiento: "Gasto".into(),
            monto: dec("50.00"),
            moneda: "EUR".into(),
            categoria_id: cat_gas,
            descripcion: "Suscripción EUR".into(),
            fecha: fecha(2026, 11, 14),
        })
        .expect("gasto EUR");

    // 4. GastoDeGrupoAplicado en USD
    AplicarCuotaDeGrupoUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(
            "nazareth",
            0,
            1,
            &[AplicarCuotaDeGrupoDto {
                evento_servidor_id: "srv-audit-1".into(),
                usuario_id: "nazareth".into(),
                grupo_id: "grp-audit".into(),
                gasto_id: "gst-audit".into(),
                nombre_grupo: "Oficina".into(),
                concepto: "Internet".into(),
                cuenta_id: Uuid::parse_str(&cta_usd.id).unwrap(),
                moneda: "USD".into(),
                monto: dec("33.33"),
                fecha: fecha(2026, 11, 18),
                incluye_redondeo: true,
                categoria_id: None,
            }],
        )
        .expect("cuota de grupo");

    // Ingreso BTC vía evento para probar 8 decimales
    repo.guardar_evento(&dominio::EventoLibro::MovimientoRegistrado(
        dominio::MovimientoRegistrado {
            id: gen.nuevo_id(),
            cuenta_id: Uuid::parse_str(&cta_btc.id).unwrap(),
            tipo: dominio::TipoMovimiento::Ingreso,
            monto: dominio::Monto::nuevo(
                dec("0.25000000"),
                dominio::CodigoMoneda::de_str("BTC").unwrap(),
            )
            .unwrap(),
            categoria_id: "cat_otros".into(),
            descripcion: "Minería".into(),
            fecha: fecha(2026, 11, 16),
            timestamp: reloj.ahora(),
            dispositivo_origen: "pc-audit".into(),
        },
    ))
    .expect("ingreso BTC");

    // 5. Tasas directa e inversa + TasaEliminada
    let tasa_erronea = RegistrarTasaUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(RegistrarTasaDto {
            moneda_origen: "EUR".into(),
            moneda_destino: "USD".into(),
            valor: dec("1.50"),
            fecha: fecha(2026, 11, 10),
            fuente: "Error de dedo".into(),
        })
        .expect("tasa errónea EUR->USD");

    EliminarTasaUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(EliminarTasaDto {
            tasa_id: tasa_erronea.id,
        })
        .expect("eliminar tasa errónea");

    // Tasa directa EUR -> USD
    RegistrarTasaUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(RegistrarTasaDto {
            moneda_origen: "EUR".into(),
            moneda_destino: "USD".into(),
            valor: dec("1.08"),
            fecha: fecha(2026, 11, 12),
            fuente: "BCE".into(),
        })
        .expect("tasa directa EUR->USD");

    // Tasa inversa USD -> VES (1100.00 / 3.00 = 366.666666... para ejercitar redondeo)
    RegistrarTasaUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(RegistrarTasaDto {
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: dec("3.00"),
            fecha: fecha(2026, 11, 20),
            fuente: "BCV".into(),
        })
        .expect("tasa inversa USD->VES");

    // Tasa directa BTC -> USD
    RegistrarTasaUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .ejecutar(RegistrarTasaDto {
            moneda_origen: "BTC".into(),
            moneda_destino: "USD".into(),
            valor: dec("90000.00"),
            fecha: fecha(2026, 11, 20),
            fuente: "CoinGecko".into(),
        })
        .expect("tasa BTC->USD");

    // Cambio de moneda base (EUR y luego USD) para ejercitar MonedaBaseCambiada
    GestionarMonedaBaseUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .cambiar(CambiarMonedaBaseDto {
            nueva_moneda_base: "EUR".into(),
        })
        .expect("base temporal EUR");
    GestionarMonedaBaseUseCase::nuevo(&mut repo, &reloj, &gen, "pc-audit")
        .cambiar(CambiarMonedaBaseDto {
            nueva_moneda_base: "USD".into(),
        })
        .expect("base final USD");

    // Exportar en claro
    let res_export = ExportarLibroUseCase::nuevo(&repo, &reloj)
        .ejecutar(ConfigurarExportacionDto {
            frase_de_paso: None,
        })
        .expect("exportar en claro");
    assert!(!res_export.cifrado);
    assert!(res_export.advertencia.is_some());

    fs::write(&ndjson_path.ruta, &res_export.bytes).expect("escribir NDJSON temporal");

    // Caso A: fecha_corte = 2026-11-24 (todas las tasas vigentes; gasto VES diferido al 28 excluido)
    let fecha_con_tasas = fecha(2026, 11, 24);
    let patrimonio_rust = ConsultarPatrimonioUseCase::nuevo(&repo)
        .ejecutar(Some(fecha_con_tasas))
        .expect("patrimonio Rust 2026-11-24");
    let json_py = ejecutar_auditoria_python(&ndjson_path.ruta, fecha_con_tasas);

    verificar_paridad_rust_python(
        &patrimonio_rust,
        &json_py,
        res_export.cantidad_eventos,
        fecha_con_tasas,
    );

    // Caso B: fecha_corte = 2026-11-30 (incluye el gasto VES movido al 2026-11-28 por nueva_fecha)
    let fecha_post_mov = fecha(2026, 11, 30);
    let patrimonio_rust_post = ConsultarPatrimonioUseCase::nuevo(&repo)
        .ejecutar(Some(fecha_post_mov))
        .expect("patrimonio Rust 2026-11-30");
    let json_py_post = ejecutar_auditoria_python(&ndjson_path.ruta, fecha_post_mov);

    verificar_paridad_rust_python(
        &patrimonio_rust_post,
        &json_py_post,
        res_export.cantidad_eventos,
        fecha_post_mov,
    );
    assert_ne!(
        patrimonio_rust.total_consolidado,
        patrimonio_rust_post.total_consolidado
    );

    // Caso C: fecha_corte = 2026-11-15 (Regla de Oro: faltan tasas BTC->USD y VES->USD, y tasa EUR->USD eliminada no cuenta)
    let fecha_sin_tasas = fecha(2026, 11, 15);
    let patrimonio_faltante = ConsultarPatrimonioUseCase::nuevo(&repo)
        .ejecutar(Some(fecha_sin_tasas))
        .expect("patrimonio Rust con tasas faltantes");
    let json_py_faltante = ejecutar_auditoria_python(&ndjson_path.ruta, fecha_sin_tasas);

    assert!(patrimonio_faltante.total_consolidado.is_none());
    verificar_paridad_rust_python(
        &patrimonio_faltante,
        &json_py_faltante,
        res_export.cantidad_eventos,
        fecha_sin_tasas,
    );

    dominio::limpiar_monedas_personalizadas();
}
