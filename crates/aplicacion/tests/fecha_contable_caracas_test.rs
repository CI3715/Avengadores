use std::sync::atomic::{AtomicU64, Ordering};

use aplicacion::{
    casos_de_uso::{
        ConsultaGastoPorCategoriaDto, ConsultarEvolucionPatrimonioUseCase,
        ConsultarGastoPorCategoriaUseCase, ConsultarPatrimonioUseCase,
        ConsultarPresupuestosMesUseCase, CrearCuentaCmd, CrearCuentaUseCase, DefinirPresupuestoDto,
        DefinirPresupuestoUseCase, RegistrarMovimientoCmd, RegistrarMovimientoUseCase,
    },
    dtos::ConsultaInformeRangoDto,
    errores::ErrorAplicacion,
    puertos::{GeneradorId, Reloj, RepositorioLibro},
};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use dominio::{CodigoMoneda, CuentaCreada, EventoLibro, TipoCuenta};
use rust_decimal::Decimal;
use uuid::Uuid;

#[derive(Default)]
struct RepoMemoria {
    eventos: Vec<EventoLibro>,
}

impl RepositorioLibro for RepoMemoria {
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

struct RelojZonaHoraria {
    utc: DateTime<Utc>,
    contable: NaiveDate,
}

impl Reloj for RelojZonaHoraria {
    fn ahora(&self) -> DateTime<Utc> {
        self.utc
    }

    fn fecha_contable(&self) -> NaiveDate {
        self.contable
    }
}

#[derive(Default)]
struct IdsSecuenciales(AtomicU64);

impl GeneradorId for IdsSecuenciales {
    fn nuevo_id(&self) -> Uuid {
        Uuid::from_u128(u128::from(self.0.fetch_add(1, Ordering::SeqCst) + 1))
    }
}

#[test]
fn cruce_medianoche_utc_y_fin_de_mes_caracas_mantiene_cuenta_patrimonio_y_presupuesto_en_noviembre()
{
    let mut repo = RepoMemoria::default();
    let ids = IdsSecuenciales::default();

    // 8:30 p. m. del 30 de noviembre en Caracas (UTC-4) => ya es 01/12 00:30 en UTC.
    let reloj_caracas_noche = RelojZonaHoraria {
        utc: Utc.with_ymd_and_hms(2026, 12, 1, 0, 30, 0).unwrap(),
        contable: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
    };

    let cuenta = CrearCuentaUseCase::nuevo(&mut repo, &reloj_caracas_noche, &ids, "pc-caracas")
        .ejecutar(CrearCuentaCmd {
            nombre: "Cartera USD".into(),
            tipo: "efectivo".into(),
            moneda: "USD".into(),
            saldo_inicial: Decimal::new(100_000, 2),
        })
        .expect("crear cuenta a las 8:30pm Caracas");

    // El evento conserva timestamp UTC pero registra fecha_contable local (2026-11-30).
    let ev_cuenta = repo
        .eventos
        .iter()
        .find_map(|e| match e {
            EventoLibro::CuentaCreada(c) => Some(c),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        ev_cuenta.timestamp,
        Utc.with_ymd_and_hms(2026, 12, 1, 0, 30, 0).unwrap()
    );
    assert_eq!(
        ev_cuenta.fecha_contable,
        Some(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap())
    );

    // Patrimonio al 30/11 (tanto explícito como por defecto) debe incluir la cuenta recién creada.
    let patrimonio_noche = ConsultarPatrimonioUseCase::nuevo(&repo)
        .con_reloj(&reloj_caracas_noche)
        .ejecutar(None)
        .unwrap();
    assert_eq!(
        patrimonio_noche.fecha_consulta,
        NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()
    );
    assert_eq!(patrimonio_noche.cuentas.len(), 1);
    assert_eq!(
        patrimonio_noche.total_consolidado,
        Some(Decimal::new(100_000, 2))
    );

    // Presupuesto y gasto registrados el 30/11 en Caracas pertenecen a 2026-11 (no 2026-12).
    let presupuesto =
        DefinirPresupuestoUseCase::nuevo(&mut repo, &reloj_caracas_noche, &ids, "pc-caracas")
            .ejecutar(DefinirPresupuestoDto {
                categoria_id: "cat-alim".into(),
                anio_mes: None,
                monto_limite: Decimal::new(50_000, 2),
                umbral_porcentaje: Some(80),
            })
            .unwrap();
    assert_eq!(presupuesto.anio_mes_inicio, "2026-11");

    RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj_caracas_noche, &ids, "pc-caracas")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta.id.to_string(),
            tipo_movimiento: "Gasto".into(),
            monto: Decimal::new(15_000, 2),
            moneda: "USD".into(),
            categoria_id: "cat-alim".into(),
            descripcion: "Cena".into(),
            fecha: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
        })
        .unwrap();

    let presupuestos_nov = ConsultarPresupuestosMesUseCase::nuevo(&repo)
        .con_reloj(&reloj_caracas_noche)
        .ejecutar(None)
        .unwrap();
    assert_eq!(presupuestos_nov.len(), 1);
    assert_eq!(presupuestos_nov[0].anio_mes, "2026-11");
    assert_eq!(presupuestos_nov[0].gastado, Some(Decimal::new(15_000, 2)));

    let informe_cat = ConsultarGastoPorCategoriaUseCase::nuevo(&repo, &reloj_caracas_noche)
        .ejecutar(ConsultaGastoPorCategoriaDto::default())
        .unwrap();
    assert_eq!(
        informe_cat.desde,
        NaiveDate::from_ymd_opt(2026, 11, 1).unwrap()
    );
    assert_eq!(
        informe_cat.hasta,
        NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()
    );
    assert_eq!(informe_cat.total_gastos, Some(Decimal::new(15_000, 2)));

    let evolucion = ConsultarEvolucionPatrimonioUseCase::nuevo(&repo, &reloj_caracas_noche)
        .ejecutar(ConsultaInformeRangoDto::default())
        .unwrap();
    assert_eq!(
        evolucion.hasta,
        NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()
    );
    assert_eq!(
        evolucion.puntos.last().unwrap().patrimonio_total,
        Some(Decimal::new(85_000, 2))
    );

    // Medianoche de Caracas: 01/12 00:05 local => 01/12 04:05 UTC.
    let reloj_caracas_medianoche = RelojZonaHoraria {
        utc: Utc.with_ymd_and_hms(2026, 12, 1, 4, 5, 0).unwrap(),
        contable: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
    };
    let patrimonio_dic = ConsultarPatrimonioUseCase::nuevo(&repo)
        .con_reloj(&reloj_caracas_medianoche)
        .ejecutar(None)
        .unwrap();
    assert_eq!(
        patrimonio_dic.fecha_consulta,
        NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()
    );
    assert_eq!(
        patrimonio_dic.total_consolidado,
        Some(Decimal::new(85_000, 2))
    );

    let presupuestos_dic = ConsultarPresupuestosMesUseCase::nuevo(&repo)
        .con_reloj(&reloj_caracas_medianoche)
        .ejecutar(None)
        .unwrap();
    assert_eq!(presupuestos_dic.len(), 1);
    assert_eq!(presupuestos_dic[0].anio_mes, "2026-12");
    assert_eq!(presupuestos_dic[0].gastado, Some(Decimal::ZERO));
}

#[test]
fn cuenta_creada_sin_fecha_contable_conserva_criterio_historico_en_respaldos() {
    let json_antiguo = r#"{
        "id": "00000000-0000-0000-0000-000000000001",
        "cuenta_id": "00000000-0000-0000-0000-000000000002",
        "nombre": "Respaldo antiguo",
        "tipo": "Efectivo",
        "moneda": "USD",
        "saldo_inicial": "100.00",
        "timestamp": "2026-10-15T14:00:00Z",
        "dispositivo_origen": "pc"
    }"#;

    let cuenta: CuentaCreada = serde_json::from_str(json_antiguo).unwrap();
    assert_eq!(cuenta.fecha_contable, None);
    assert_eq!(cuenta.moneda, CodigoMoneda::USD);
    assert_eq!(cuenta.tipo, TipoCuenta::Efectivo);
    assert_eq!(
        cuenta.fecha_alta_contable(),
        NaiveDate::from_ymd_opt(2026, 10, 15).unwrap()
    );
}
