use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

use aplicacion::{
    casos_de_uso::{
        ConsultarPresupuestosMesUseCase, DefinirPresupuestoDto, DefinirPresupuestoUseCase,
        RegistrarMovimientoCmd, RegistrarMovimientoUseCase,
    },
    dtos::MovimientoDetalleDto,
    errores::ErrorAplicacion,
    puertos::{GeneradorId, Reloj, RepositorioLibro},
    soporte_presupuestos_pi::{AvisoPresupuesto, EstadoPresupuesto},
};
use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use dominio::{
    CodigoMoneda, CuentaCreada, EventoLibro, MonedaBaseCambiada, TasaRegistrada, TipoCuenta,
};
use rust_decimal::Decimal;
use uuid::Uuid;

#[derive(Default)]
struct Repo {
    eventos: Vec<EventoLibro>,
}

impl RepositorioLibro for Repo {
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion> {
        self.eventos.push(evento.clone());
        Ok(())
    }

    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion> {
        Ok(self.eventos.clone())
    }

    fn existe_cuenta_con_nombre(&self, _: &str) -> Result<bool, ErrorAplicacion> {
        Ok(false)
    }
}

#[derive(Default)]
struct RelojPrueba(AtomicI64);

impl Reloj for RelojPrueba {
    fn ahora(&self) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 3, 12, 0, 0).unwrap()
            + Duration::seconds(self.0.fetch_add(1, Ordering::SeqCst))
    }
}

#[derive(Default)]
struct Ids(AtomicU64);

impl GeneradorId for Ids {
    fn nuevo_id(&self) -> Uuid {
        Uuid::from_u128(u128::from(self.0.fetch_add(1, Ordering::SeqCst) + 1))
    }
}

fn dia(numero: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, numero).unwrap()
}

fn tasa(repo: &mut Repo, reloj: &RelojPrueba, ids: &Ids, fecha: NaiveDate, valor: i64) {
    repo.guardar_evento(&EventoLibro::TasaRegistrada(TasaRegistrada {
        id: ids.nuevo_id(),
        moneda_origen: "USD".into(),
        moneda_destino: "VES".into(),
        valor: Decimal::from(valor),
        fecha,
        fuente: "Prueba".into(),
        timestamp: reloj.ahora(),
        dispositivo_origen: "prueba".into(),
    }))
    .unwrap();
}

fn preparar(con_tasa: bool) -> (Repo, RelojPrueba, Ids, Uuid, Uuid) {
    let (mut repo, reloj, ids) = (Repo::default(), RelojPrueba::default(), Ids::default());
    let cuenta_ves = ids.nuevo_id();
    let cuenta_usd = ids.nuevo_id();

    for (cuenta_id, moneda) in [
        (cuenta_ves, CodigoMoneda::VES),
        (cuenta_usd, CodigoMoneda::USD),
    ] {
        repo.guardar_evento(&EventoLibro::CuentaCreada(CuentaCreada {
            id: ids.nuevo_id(),
            cuenta_id,
            nombre: format!("Efectivo {}", moneda.as_str()),
            tipo: TipoCuenta::Efectivo,
            moneda,
            saldo_inicial: Decimal::ZERO,
            fecha_contable: None,
            timestamp: Utc.with_ymd_and_hms(2026, 11, 1, 0, 0, 0).unwrap(),
            dispositivo_origen: "prueba".into(),
        }))
        .unwrap();
    }

    repo.guardar_evento(&EventoLibro::MonedaBaseCambiada(MonedaBaseCambiada {
        id: ids.nuevo_id(),
        nueva_moneda_base: "VES".into(),
        timestamp: reloj.ahora(),
        dispositivo_origen: "prueba".into(),
    }))
    .unwrap();

    if con_tasa {
        tasa(&mut repo, &reloj, &ids, dia(1), 887);
    }

    DefinirPresupuestoUseCase::nuevo(&mut repo, &reloj, &ids, "prueba")
        .ejecutar(DefinirPresupuestoDto {
            categoria_id: "cat-alim".into(),
            monto_limite: Decimal::from(60000),
            umbral_porcentaje: None,
            anio_mes: Some("2026-11".into()),
        })
        .unwrap();

    (repo, reloj, ids, cuenta_ves, cuenta_usd)
}

fn gasto(
    repo: &mut Repo,
    reloj: &RelojPrueba,
    ids: &Ids,
    cuenta_id: Uuid,
    moneda: &str,
    monto: i64,
    fecha: NaiveDate,
) -> MovimientoDetalleDto {
    RegistrarMovimientoUseCase::nuevo(repo, reloj, ids, "prueba")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta_id.to_string(),
            tipo_movimiento: "Gasto".into(),
            monto: Decimal::from(monto),
            moneda: moneda.into(),
            categoria_id: "cat-alim".into(),
            descripcion: "Compra".into(),
            fecha,
        })
        .unwrap()
}

fn consultar(repo: &Repo) -> aplicacion::casos_de_uso::PresupuestoMesDto {
    ConsultarPresupuestosMesUseCase::nuevo(repo)
        .ejecutar(Some("2026-11"))
        .unwrap()
        .into_iter()
        .find(|presupuesto| presupuesto.categoria_id == "cat-alim")
        .unwrap()
}

#[test]
fn ejemplo_60000_avisos_y_tasa_posterior_no_revalora_gastos() {
    let (mut repo, reloj, ids, ves, usd) = preparar(true);

    assert!(gasto(&mut repo, &reloj, &ids, ves, "VES", 20000, dia(2))
        .avisos_presupuesto
        .is_empty());
    assert!(gasto(&mut repo, &reloj, &ids, usd, "USD", 30, dia(3))
        .avisos_presupuesto
        .is_empty());

    assert_eq!(consultar(&repo).gastado, Some(Decimal::from(46610)));

    let cerca = gasto(&mut repo, &reloj, &ids, ves, "VES", 5000, dia(4));
    assert_eq!(cerca.avisos_presupuesto.len(), 1);
    assert_eq!(
        cerca.avisos_presupuesto[0].aviso,
        AvisoPresupuesto::CercaDelLimite
    );
    assert_eq!(consultar(&repo).porcentaje, Some(86));

    let excedido = gasto(&mut repo, &reloj, &ids, ves, "VES", 9000, dia(5));
    assert_eq!(excedido.avisos_presupuesto.len(), 1);
    assert_eq!(
        excedido.avisos_presupuesto[0].aviso,
        AvisoPresupuesto::Excedido {
            monto_excedido: Decimal::from(610)
        },
    );

    tasa(&mut repo, &reloj, &ids, dia(20), 1000);

    let presupuesto = consultar(&repo);
    assert_eq!(presupuesto.gastado, Some(Decimal::from(60610)));
    assert_eq!(presupuesto.porcentaje, Some(101));
    assert_eq!(
        presupuesto.estado,
        Some(EstadoPresupuesto::Excedido {
            monto_excedido: Decimal::from(610),
        })
    );

    let siguiente = gasto(&mut repo, &reloj, &ids, ves, "VES", 1, dia(6));
    assert!(siguiente.avisos_presupuesto.is_empty());
    assert_eq!(consultar(&repo).gastado, Some(Decimal::from(60611)));
}

#[test]
fn cruce_exacto_del_80_por_ciento_avisa_una_vez() {
    let (mut repo, reloj, ids, ves, _) = preparar(true);

    let primero = gasto(&mut repo, &reloj, &ids, ves, "VES", 48000, dia(2));
    assert_eq!(primero.avisos_presupuesto.len(), 1);
    assert_eq!(
        primero.avisos_presupuesto[0].aviso,
        AvisoPresupuesto::CercaDelLimite
    );

    let segundo = gasto(&mut repo, &reloj, &ids, ves, "VES", 1, dia(3));
    assert!(segundo.avisos_presupuesto.is_empty());
}

#[test]
fn tasa_faltante_informa_sin_bloquear_el_registro() {
    let (mut repo, reloj, ids, _, usd) = preparar(false);

    let registrado = gasto(&mut repo, &reloj, &ids, usd, "USD", 30, dia(3));
    assert!(registrado.advertencia_presupuesto.is_some());
    assert!(registrado.avisos_presupuesto.is_empty());

    let incompleto = consultar(&repo);
    assert_eq!(incompleto.gastado, None);
    assert_eq!(incompleto.porcentaje, None);
    assert_eq!(incompleto.estado, None);
    assert!(incompleto.tasas_faltantes[0].contains("USD"));
    assert!(incompleto.tasas_faltantes[0].contains("VES"));

    // Una tasa posterior al gasto no resuelve la conversión histórica.
    tasa(&mut repo, &reloj, &ids, dia(20), 1000);
    assert_eq!(consultar(&repo).porcentaje, None);

    tasa(&mut repo, &reloj, &ids, dia(1), 887);
    assert_eq!(consultar(&repo).gastado, Some(Decimal::from(26610)));
}
