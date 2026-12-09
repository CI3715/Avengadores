use std::time::Instant;

use aplicacion::{
    casos_de_uso::{ConsultarEvolucionMensualUseCase, ConsultarEvolucionPatrimonioUseCase},
    puertos::{Reloj, RepositorioLibro},
    ConsultaInformeRangoDto, ErrorAplicacion,
};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use dominio::{
    CodigoMoneda, CuentaCreada, EventoLibro, Monto, MovimientoRegistrado, TasaRegistrada,
    TipoCuenta, TipoMovimiento,
};
use rust_decimal::Decimal;
use uuid::Uuid;

#[derive(Default)]
struct RepositorioEnMemoria {
    eventos: Vec<EventoLibro>,
}

impl RepositorioEnMemoria {
    fn nuevo() -> Self {
        Self::default()
    }
}

impl RepositorioLibro for RepositorioEnMemoria {
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion> {
        self.eventos.push(evento.clone());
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
                    if cuenta.nombre.trim().to_lowercase() == nombre.trim().to_lowercase()
            )
        }))
    }
}

struct RelojFijo(DateTime<Utc>);

impl Reloj for RelojFijo {
    fn ahora(&self) -> DateTime<Utc> {
        self.0
    }
}

#[test]
fn informes_e10_ventana_12_meses_y_sin_datos() {
    let repo = RepositorioEnMemoria::nuevo();
    let reloj = RelojFijo(Utc.with_ymd_and_hms(2026, 12, 7, 12, 0, 0).unwrap());

    let pat_uc = ConsultarEvolucionPatrimonioUseCase::nuevo(&repo, &reloj);
    let pat = pat_uc.ejecutar(ConsultaInformeRangoDto::default()).unwrap();
    assert!(!pat.hay_datos);
    assert_eq!(pat.desde, NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
    assert_eq!(pat.hasta, NaiveDate::from_ymd_opt(2026, 12, 7).unwrap());
    assert_eq!(pat.puntos.len(), 12);

    let evo_uc = ConsultarEvolucionMensualUseCase::nuevo(&repo, &reloj);
    let evo = evo_uc.ejecutar(ConsultaInformeRangoDto::default()).unwrap();
    assert!(!evo.hay_datos);
    assert_eq!(evo.meses.len(), 12);
}

#[test]
fn rendimiento_informes_e10_50_000_movimientos_en_menos_de_1_segundo() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let cuenta_usd = Uuid::new_v4();
    let cuenta_eur = Uuid::new_v4();
    let ts = Utc.with_ymd_and_hms(2026, 1, 1, 8, 0, 0).unwrap();
    let usd = CodigoMoneda::de_str("USD").unwrap();
    let eur = CodigoMoneda::de_str("EUR").unwrap();

    let mut eventos = Vec::with_capacity(50_010);
    eventos.push(EventoLibro::CuentaCreada(CuentaCreada {
        id: Uuid::new_v4(),
        cuenta_id: cuenta_usd,
        nombre: "Banco USD".to_string(),
        tipo: TipoCuenta::Banco,
        moneda: usd,
        saldo_inicial: Decimal::from(5000),
        fecha_contable: None,
        timestamp: ts,
        dispositivo_origen: "bench".to_string(),
    }));
    eventos.push(EventoLibro::CuentaCreada(CuentaCreada {
        id: Uuid::new_v4(),
        cuenta_id: cuenta_eur,
        nombre: "Banco EUR".to_string(),
        tipo: TipoCuenta::Banco,
        moneda: eur,
        saldo_inicial: Decimal::from(2000),
        fecha_contable: None,
        timestamp: ts,
        dispositivo_origen: "bench".to_string(),
    }));

    for m in 1..=12u32 {
        eventos.push(EventoLibro::TasaRegistrada(TasaRegistrada {
            id: Uuid::new_v4(),
            moneda_origen: "EUR".to_string(),
            moneda_destino: "USD".to_string(),
            valor: Decimal::new(110 + i64::from(m), 2),
            fecha: NaiveDate::from_ymd_opt(2026, m, 1).unwrap(),
            fuente: "bench".to_string(),
            timestamp: ts,
            dispositivo_origen: "bench".to_string(),
        }));
    }

    for i in 0..50_000usize {
        let mes = ((i % 12) + 1) as u32;
        let dia = ((i % 28) + 1) as u32;
        let es_ingreso = i % 5 == 0;
        let usa_eur = i % 3 == 0;
        eventos.push(EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
            id: Uuid::new_v4(),
            cuenta_id: if usa_eur { cuenta_eur } else { cuenta_usd },
            tipo: if es_ingreso {
                TipoMovimiento::Ingreso
            } else {
                TipoMovimiento::Gasto
            },
            monto: Monto::nuevo(
                Decimal::from(10 + (i % 50) as i64),
                if usa_eur { eur } else { usd },
            )
            .unwrap(),
            fecha: NaiveDate::from_ymd_opt(2026, mes, dia).unwrap(),
            categoria_id: if es_ingreso {
                "cat-salario".to_string()
            } else {
                "cat-comida".to_string()
            },
            descripcion: format!("Mov {}", i),
            timestamp: ts,
            dispositivo_origen: "bench".to_string(),
        }));
    }

    repo.eventos = eventos;
    let reloj = RelojFijo(Utc.with_ymd_and_hms(2026, 12, 31, 12, 0, 0).unwrap());

    let inicio_pat = Instant::now();
    let pat = ConsultarEvolucionPatrimonioUseCase::nuevo(&repo, &reloj)
        .ejecutar(ConsultaInformeRangoDto::default())
        .unwrap();
    let duracion_pat = inicio_pat.elapsed();
    assert!(pat.hay_datos);
    assert_eq!(pat.puntos.len(), 12);
    assert!(
        duracion_pat.as_millis() < 1000,
        "Patrimonio 50k tardó {} ms",
        duracion_pat.as_millis()
    );

    let inicio_evo = Instant::now();
    let evo = ConsultarEvolucionMensualUseCase::nuevo(&repo, &reloj)
        .ejecutar(ConsultaInformeRangoDto::default())
        .unwrap();
    let duracion_evo = inicio_evo.elapsed();
    assert!(evo.hay_datos);
    assert_eq!(evo.meses.len(), 12);
    assert!(
        duracion_evo.as_millis() < 1000,
        "Evolución mensual 50k tardó {} ms",
        duracion_evo.as_millis()
    );
}
