use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::NaiveDate;
use dominio::{
    ordenar_eventos_canonicamente, ErrorDominio, EventoLibro, Monto, TasaRegistrada, TipoMovimiento,
};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::{
    dtos::{MesEvolucionDto, MonedaDto, PuntoPatrimonioMensualDto},
    errores::{validacion, ErrorAplicacion},
    soporte_entrega4::formatear,
    soporte_informes_pi::{
        buscar_tasa_binaria, calcular_neto_opcional, clasificar_flujo_mensual,
        generar_cierres_mensuales,
    },
};

/// Índice en memoria para resolver tasas de cambio en O(log T) por par de monedas.
pub(crate) struct IndiceTasas {
    pares: HashMap<(String, String), Vec<(NaiveDate, Decimal)>>,
}

impl IndiceTasas {
    pub(crate) fn construir(mut tasas: Vec<TasaRegistrada>) -> Self {
        tasas.sort_by(|a, b| {
            a.fecha
                .cmp(&b.fecha)
                .then(a.timestamp.cmp(&b.timestamp))
                .then(a.id.cmp(&b.id))
        });

        let mut pares: HashMap<(String, String), Vec<(NaiveDate, Decimal)>> = HashMap::new();
        for tasa in tasas {
            if tasa.valor > Decimal::ZERO {
                pares
                    .entry((tasa.moneda_origen, tasa.moneda_destino))
                    .or_default()
                    .push((tasa.fecha, tasa.valor));
            }
        }

        Self { pares }
    }

    /// Convierte `cantidad` desde `origen` a `destino` usando la tasa vigente a `fecha`.
    pub(crate) fn convertir(
        &self,
        cantidad: Decimal,
        origen: &str,
        destino: &str,
        fecha: NaiveDate,
    ) -> Result<Decimal, ErrorAplicacion> {
        if origen == destino || cantidad == Decimal::ZERO {
            return Ok(cantidad);
        }

        if let Some(lista) = self.pares.get(&(origen.to_string(), destino.to_string())) {
            if let Some(valor) = buscar_tasa_binaria(lista, fecha) {
                return cantidad
                    .checked_mul(valor)
                    .ok_or_else(|| validacion("monto", "La conversión excede el rango decimal."));
            }
        }

        if let Some(lista) = self.pares.get(&(destino.to_string(), origen.to_string())) {
            if let Some(valor) = buscar_tasa_binaria(lista, fecha) {
                return cantidad
                    .checked_div(valor)
                    .ok_or_else(|| validacion("monto", "La conversión excede el rango decimal."));
            }
        }

        Err(ErrorDominio::TasaFaltante {
            origen: origen.to_string(),
            destino: destino.to_string(),
            fecha,
        }
        .into())
    }
}

struct CuentaSnapshot {
    id: Uuid,
    fecha_creacion: NaiveDate,
    moneda: String,
    saldo_inicial: Decimal,
}

struct MovimientoSnapshot {
    cuenta_id: Uuid,
    tipo: TipoMovimiento,
    monto: Monto,
    fecha: NaiveDate,
    categoria_id: String,
}

fn extraer_cuentas_y_movimientos(
    eventos: &[EventoLibro],
) -> Result<(Vec<CuentaSnapshot>, Vec<MovimientoSnapshot>), ErrorAplicacion> {
    let mut vistos = HashMap::new();
    for evento in eventos {
        if let Some(previo) = vistos.insert(evento.id(), evento.clone()) {
            if previo != *evento {
                return Err(validacion(
                    "evento",
                    "Hay eventos con el mismo identificador y datos diferentes.",
                ));
            }
        }
    }

    let mut ordenados: Vec<_> = vistos.into_values().collect();
    ordenar_eventos_canonicamente(&mut ordenados);

    let mut cuentas = BTreeMap::new();
    let mut movimientos: BTreeMap<Uuid, (MovimientoSnapshot, bool)> = BTreeMap::new();

    for evento in &ordenados {
        match evento {
            EventoLibro::CuentaCreada(e) => {
                if cuentas.contains_key(&e.cuenta_id) {
                    return Err(validacion("cuenta", "Cuenta creada más de una vez."));
                }
                Monto::nuevo(e.saldo_inicial, e.moneda)?;
                cuentas.insert(
                    e.cuenta_id,
                    CuentaSnapshot {
                        id: e.cuenta_id,
                        fecha_creacion: e.fecha_alta_contable(),
                        moneda: e.moneda.as_str().to_string(),
                        saldo_inicial: e.saldo_inicial,
                    },
                );
            }
            EventoLibro::MovimientoRegistrado(e) => {
                movimientos.insert(
                    e.id,
                    (
                        MovimientoSnapshot {
                            cuenta_id: e.cuenta_id,
                            tipo: e.tipo,
                            monto: e.monto,
                            fecha: e.fecha,
                            categoria_id: e.categoria_id.clone(),
                        },
                        false,
                    ),
                );
            }
            EventoLibro::GastoDeGrupoAplicado(e) => {
                movimientos.insert(
                    e.id,
                    (
                        MovimientoSnapshot {
                            cuenta_id: e.cuenta_id,
                            tipo: TipoMovimiento::Gasto,
                            monto: e.monto,
                            fecha: e.fecha,
                            categoria_id: e.categoria_efectiva().to_string(),
                        },
                        true,
                    ),
                );
            }
            _ => {}
        }
    }

    for evento in &ordenados {
        if let EventoLibro::MovimientoCorregido(e) = evento {
            let (mov, es_de_grupo) =
                movimientos
                    .get_mut(&e.movimiento_original_id)
                    .ok_or_else(|| {
                        validacion(
                            "movimiento",
                            "La corrección no tiene un movimiento original.",
                        )
                    })?;
            if *es_de_grupo {
                return Err(ErrorDominio::MovimientoDeGrupoNoEditable.into());
            }
            if mov.cuenta_id != e.cuenta_id
                || mov.monto.moneda != e.nuevo_monto_vigente.moneda
                || mov.monto.moneda != e.monto_ajuste.moneda
            {
                return Err(validacion(
                    "movimiento",
                    "La corrección no corresponde a la cuenta o moneda original.",
                ));
            }
            if e.nuevo_monto_vigente.cantidad < Decimal::ZERO {
                return Err(validacion(
                    "monto",
                    "El monto corregido no puede ser negativo.",
                ));
            }
            mov.monto = e.nuevo_monto_vigente;
            if let Some(nueva_fecha) = e.nueva_fecha {
                mov.fecha = nueva_fecha;
            }
            if let Some(nueva_cat) = &e.nueva_categoria_id {
                mov.categoria_id = nueva_cat.clone();
            }
        }
    }

    let mut cuentas_vec: Vec<_> = cuentas.into_values().collect();
    cuentas_vec.sort_by_key(|c| (c.fecha_creacion, c.id));

    let mut movs_vec: Vec<_> = movimientos.into_values().map(|(m, _)| m).collect();
    movs_vec.sort_by_key(|m| m.fecha);

    Ok((cuentas_vec, movs_vec))
}

/// Proyecta la evolución mensual del patrimonio total al cierre de cada mes en un solo paso O(N log T).
pub(crate) fn proyectar_patrimonio_mensual(
    eventos: &[EventoLibro],
    tasas: &[TasaRegistrada],
    moneda_base: &MonedaDto,
    desde: NaiveDate,
    hasta: NaiveDate,
    cuenta_filtro: Option<Uuid>,
) -> Result<(Vec<PuntoPatrimonioMensualDto>, bool), ErrorAplicacion> {
    let (cuentas, movimientos) = extraer_cuentas_y_movimientos(eventos)?;
    if let Some(id_filtro) = cuenta_filtro {
        if !cuentas.iter().any(|c| c.id == id_filtro) {
            return Err(validacion("cuenta_id", "La cuenta indicada no existe."));
        }
    }

    let indice_tasas = IndiceTasas::construir(tasas.to_vec());
    let cierres = generar_cierres_mensuales(desde, hasta);

    let mut saldos_activos: BTreeMap<Uuid, (String, Decimal)> = BTreeMap::new();
    let mut deltas_previos_al_alta: BTreeMap<Uuid, (String, Decimal)> = BTreeMap::new();
    let mut idx_cuenta = 0;
    let mut idx_mov = 0;
    let mut puntos = Vec::with_capacity(cierres.len());
    let mut hay_datos = false;

    for cierre in cierres {
        while idx_cuenta < cuentas.len() && cuentas[idx_cuenta].fecha_creacion <= cierre {
            let c = &cuentas[idx_cuenta];
            if cuenta_filtro.is_none_or(|f| f == c.id) {
                let mut saldo_base = c.saldo_inicial;
                if let Some((moneda_delta, delta_previo)) = deltas_previos_al_alta.remove(&c.id) {
                    if c.moneda != moneda_delta {
                        return Err(validacion(
                            "moneda",
                            "Moneda del movimiento incompatible con la cuenta.",
                        ));
                    }
                    saldo_base = saldo_base
                        .checked_add(delta_previo)
                        .ok_or_else(|| validacion("saldo", "Saldo fuera de rango decimal."))?;
                }
                saldos_activos.insert(c.id, (c.moneda.clone(), saldo_base));
                hay_datos = true;
            }
            idx_cuenta += 1;
        }

        while idx_mov < movimientos.len() && movimientos[idx_mov].fecha <= cierre {
            let m = &movimientos[idx_mov];
            if cuenta_filtro.is_none_or(|f| f == m.cuenta_id) {
                let delta = if m.tipo == TipoMovimiento::Ingreso {
                    m.monto.cantidad
                } else {
                    -m.monto.cantidad
                };
                if let Some((moneda, saldo)) = saldos_activos.get_mut(&m.cuenta_id) {
                    if moneda != m.monto.moneda.as_str() {
                        return Err(validacion(
                            "moneda",
                            "Moneda del movimiento incompatible con la cuenta.",
                        ));
                    }
                    *saldo = saldo
                        .checked_add(delta)
                        .ok_or_else(|| validacion("saldo", "Saldo fuera de rango decimal."))?;
                } else {
                    let entry = deltas_previos_al_alta
                        .entry(m.cuenta_id)
                        .or_insert_with(|| (m.monto.moneda.as_str().to_string(), Decimal::ZERO));
                    if entry.0 != m.monto.moneda.as_str() {
                        return Err(validacion(
                            "moneda",
                            "Moneda del movimiento incompatible con la cuenta.",
                        ));
                    }
                    entry.1 = entry
                        .1
                        .checked_add(delta)
                        .ok_or_else(|| validacion("saldo", "Saldo fuera de rango decimal."))?;
                }
            }
            idx_mov += 1;
        }

        let mut total = Decimal::ZERO;
        let mut faltantes = BTreeSet::new();

        for (moneda, saldo) in saldos_activos.values() {
            if *saldo == Decimal::ZERO || moneda == &moneda_base.codigo {
                total = total
                    .checked_add(*saldo)
                    .ok_or_else(|| validacion("saldo", "Patrimonio fuera de rango decimal."))?;
                continue;
            }
            match indice_tasas.convertir(*saldo, moneda, &moneda_base.codigo, cierre) {
                Ok(convertido) => {
                    total = total
                        .checked_add(convertido)
                        .ok_or_else(|| validacion("saldo", "Patrimonio fuera de rango decimal."))?;
                }
                Err(_) => {
                    faltantes.insert(format!("{}/{}", moneda, moneda_base.codigo));
                }
            }
        }

        let (patrimonio_total, patrimonio_formateado) =
            if !faltantes.is_empty() || saldos_activos.is_empty() {
                (None, None)
            } else {
                let redondeado = total.round_dp(u32::from(moneda_base.decimales));
                let fmt = formatear(redondeado, &moneda_base.simbolo, moneda_base.decimales);
                (Some(redondeado), Some(fmt))
            };

        puntos.push(PuntoPatrimonioMensualDto {
            mes: cierre.format("%Y-%m").to_string(),
            fecha_cierre: cierre,
            patrimonio_total,
            patrimonio_formateado,
            tasas_faltantes: faltantes.into_iter().collect(),
        });
    }

    Ok((puntos, hay_datos))
}

#[derive(Default)]
struct AcumuladoMes {
    ingresos: Decimal,
    gastos: Decimal,
    ingreso_incompleto: bool,
    gasto_incompleto: bool,
    tasas_faltantes: BTreeSet<String>,
}

/// Proyecta la evolución mensual de ingresos, gastos y resultado neto en un solo paso O(N log T).
pub(crate) fn proyectar_evolucion_mensual(
    eventos: &[EventoLibro],
    tasas: &[TasaRegistrada],
    moneda_base: &MonedaDto,
    desde: NaiveDate,
    hasta: NaiveDate,
    cuenta_filtro: Option<Uuid>,
) -> Result<(Vec<MesEvolucionDto>, bool), ErrorAplicacion> {
    let (cuentas, movimientos) = extraer_cuentas_y_movimientos(eventos)?;
    if let Some(id_filtro) = cuenta_filtro {
        if !cuentas.iter().any(|c| c.id == id_filtro) {
            return Err(validacion("cuenta_id", "La cuenta indicada no existe."));
        }
    }

    let indice_tasas = IndiceTasas::construir(tasas.to_vec());
    let cierres = generar_cierres_mensuales(desde, hasta);
    let mut por_mes: BTreeMap<String, AcumuladoMes> = cierres
        .iter()
        .map(|c| (c.format("%Y-%m").to_string(), AcumuladoMes::default()))
        .collect();

    let mut hay_datos = false;
    let dec_base = u32::from(moneda_base.decimales);

    for m in &movimientos {
        if m.fecha < desde || m.fecha > hasta || cuenta_filtro.is_some_and(|f| f != m.cuenta_id) {
            continue;
        }
        let mes_clave = m.fecha.format("%Y-%m").to_string();
        let Some(acum) = por_mes.get_mut(&mes_clave) else {
            continue;
        };
        hay_datos = true;

        match indice_tasas.convertir(
            m.monto.cantidad,
            m.monto.moneda.as_str(),
            &moneda_base.codigo,
            m.fecha,
        ) {
            Ok(monto_base) => {
                let (ing, gas) = clasificar_flujo_mensual(
                    m.tipo == TipoMovimiento::Ingreso,
                    m.tipo == TipoMovimiento::Gasto,
                    monto_base,
                );
                acum.ingresos = acum
                    .ingresos
                    .checked_add(ing)
                    .ok_or_else(|| validacion("monto", "Total de ingresos fuera de rango."))?;
                acum.gastos = acum
                    .gastos
                    .checked_add(gas)
                    .ok_or_else(|| validacion("monto", "Total de gastos fuera de rango."))?;
            }
            Err(_) => {
                if m.tipo == TipoMovimiento::Ingreso {
                    acum.ingreso_incompleto = true;
                } else {
                    acum.gasto_incompleto = true;
                }
                acum.tasas_faltantes.insert(format!(
                    "{}/{}",
                    m.monto.moneda.as_str(),
                    moneda_base.codigo
                ));
            }
        }
    }

    let meses = por_mes
        .into_iter()
        .map(|(mes, acum)| {
            let ingresos = (!acum.ingreso_incompleto).then(|| acum.ingresos.round_dp(dec_base));
            let gastos = (!acum.gasto_incompleto).then(|| acum.gastos.round_dp(dec_base));
            let resultado_neto = calcular_neto_opcional(ingresos, gastos);

            MesEvolucionDto {
                mes,
                ingresos,
                gastos,
                resultado_neto,
                ingresos_formateado: ingresos
                    .map(|v| formatear(v, &moneda_base.simbolo, moneda_base.decimales)),
                gastos_formateado: gastos
                    .map(|v| formatear(v, &moneda_base.simbolo, moneda_base.decimales)),
                resultado_neto_formateado: resultado_neto
                    .map(|v| formatear(v, &moneda_base.simbolo, moneda_base.decimales)),
                tasas_faltantes: acum.tasas_faltantes.into_iter().collect(),
            }
        })
        .collect();

    Ok((meses, hay_datos))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    fn tasa_ejemplo(
        origen: &str,
        destino: &str,
        fecha: NaiveDate,
        valor: Decimal,
    ) -> TasaRegistrada {
        TasaRegistrada {
            id: Uuid::new_v4(),
            moneda_origen: origen.to_string(),
            moneda_destino: destino.to_string(),
            valor,
            fecha,
            fuente: "test".to_string(),
            timestamp: Utc::now(),
            dispositivo_origen: "dev".to_string(),
        }
    }

    #[test]
    fn indice_tasas_resuelve_directa_inversa_y_faltante() {
        let f1 = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let f2 = NaiveDate::from_ymd_opt(2026, 2, 1).unwrap();
        let indice = IndiceTasas::construir(vec![
            tasa_ejemplo("USD", "VES", f1, Decimal::from(36)),
            tasa_ejemplo("USD", "VES", f2, Decimal::from(40)),
        ]);

        assert_eq!(
            indice
                .convertir(Decimal::from(10), "USD", "VES", f1)
                .unwrap(),
            Decimal::from(360)
        );
        assert_eq!(
            indice
                .convertir(Decimal::from(400), "VES", "USD", f2)
                .unwrap(),
            Decimal::from(10)
        );
        assert!(indice
            .convertir(
                Decimal::from(10),
                "EUR",
                "USD",
                NaiveDate::from_ymd_opt(2026, 2, 15).unwrap()
            )
            .is_err());
    }

    #[test]
    fn patrimonio_mensual_calcula_evolucion_y_marca_tasa_faltante() {
        use chrono::TimeZone;
        use dominio::{CodigoMoneda, CuentaCreada, MovimientoRegistrado, TipoCuenta};

        let c1 = Uuid::new_v4();
        let c2 = Uuid::new_v4();
        let ts_ene = Utc.with_ymd_and_hms(2026, 1, 5, 12, 0, 0).unwrap();
        let ts_feb = Utc.with_ymd_and_hms(2026, 2, 2, 12, 0, 0).unwrap();

        let eventos = vec![
            EventoLibro::CuentaCreada(CuentaCreada {
                id: Uuid::new_v4(),
                cuenta_id: c1,
                nombre: "Efectivo USD".to_string(),
                tipo: TipoCuenta::Efectivo,
                moneda: CodigoMoneda::de_str("USD").unwrap(),
                saldo_inicial: Decimal::from(100),
                fecha_contable: None,
                timestamp: ts_ene,
                dispositivo_origen: "dev".to_string(),
            }),
            EventoLibro::CuentaCreada(CuentaCreada {
                id: Uuid::new_v4(),
                cuenta_id: c2,
                nombre: "Euro".to_string(),
                tipo: TipoCuenta::Banco,
                moneda: CodigoMoneda::de_str("EUR").unwrap(),
                saldo_inicial: Decimal::from(50),
                fecha_contable: None,
                timestamp: ts_feb,
                dispositivo_origen: "dev".to_string(),
            }),
            EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
                id: Uuid::new_v4(),
                cuenta_id: c1,
                tipo: TipoMovimiento::Ingreso,
                monto: Monto::nuevo(Decimal::from(50), CodigoMoneda::de_str("USD").unwrap())
                    .unwrap(),
                fecha: NaiveDate::from_ymd_opt(2026, 3, 10).unwrap(),
                categoria_id: "cat-salario".to_string(),
                descripcion: "Salario".to_string(),
                timestamp: ts_feb,
                dispositivo_origen: "dev".to_string(),
            }),
        ];

        // Tasa EUR->USD solo desde marzo (febrero queda sin tasa!)
        let tasas = vec![tasa_ejemplo(
            "EUR",
            "USD",
            NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            Decimal::new(11, 1), // 1.1
        )];

        let usd = MonedaDto {
            codigo: "USD".to_string(),
            nombre: "Dolar".to_string(),
            simbolo: "$".to_string(),
            decimales: 2,
            es_de_fabrica: true,
        };

        let (puntos, hay_datos) = proyectar_patrimonio_mensual(
            &eventos,
            &tasas,
            &usd,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(),
            None,
        )
        .unwrap();

        assert!(hay_datos);
        assert_eq!(puntos.len(), 3);
        assert_eq!(puntos[0].patrimonio_total, Some(Decimal::new(10000, 2)));
        assert_eq!(puntos[1].patrimonio_total, None);
        assert_eq!(puntos[1].tasas_faltantes, vec!["EUR/USD".to_string()]);
        // Marzo: 100 + 50 USD + 50 EUR * 1.1 = 205.00
        assert_eq!(puntos[2].patrimonio_total, Some(Decimal::new(20500, 2)));

        // Filtro por cuenta c1 no falla por tasa EUR
        let (solo_c1, _) = proyectar_patrimonio_mensual(
            &eventos,
            &tasas,
            &usd,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(),
            Some(c1),
        )
        .unwrap();
        assert_eq!(solo_c1[1].patrimonio_total, Some(Decimal::new(10000, 2)));
    }

    #[test]
    fn evolucion_mensual_valora_por_fecha_incluye_cuotas_y_marca_tasa_faltante() {
        use chrono::TimeZone;
        use dominio::{
            CodigoMoneda, CuentaCreada, GastoDeGrupoAplicado, MovimientoRegistrado, TipoCuenta,
        };

        let c1 = Uuid::new_v4();
        let ts = Utc.with_ymd_and_hms(2026, 1, 2, 10, 0, 0).unwrap();
        let eur = CodigoMoneda::de_str("EUR").unwrap();
        let usd = CodigoMoneda::de_str("USD").unwrap();

        let eventos = vec![
            EventoLibro::CuentaCreada(CuentaCreada {
                id: Uuid::new_v4(),
                cuenta_id: c1,
                nombre: "Cuenta".to_string(),
                tipo: TipoCuenta::Banco,
                moneda: usd,
                saldo_inicial: Decimal::ZERO,
                fecha_contable: None,
                timestamp: ts,
                dispositivo_origen: "dev".to_string(),
            }),
            EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
                id: Uuid::new_v4(),
                cuenta_id: c1,
                tipo: TipoMovimiento::Ingreso,
                monto: Monto::nuevo(Decimal::from(100), eur).unwrap(),
                fecha: NaiveDate::from_ymd_opt(2026, 1, 10).unwrap(),
                categoria_id: "cat-salario".to_string(),
                descripcion: "Pago".to_string(),
                timestamp: ts,
                dispositivo_origen: "dev".to_string(),
            }),
            EventoLibro::GastoDeGrupoAplicado(GastoDeGrupoAplicado {
                id: Uuid::new_v4(),
                evento_servidor_id: "evt-1".to_string(),
                grupo_id: "grupo-1".to_string(),
                gasto_id: Uuid::new_v4().to_string(),
                cuenta_id: c1,
                monto: Monto::nuevo(Decimal::from(30), usd).unwrap(),
                fecha: NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
                descripcion: "Cena".to_string(),
                incluye_redondeo: false,
                categoria_id: None,
                timestamp: ts,
                dispositivo_origen: "dev".to_string(),
            }),
            // Febrero: gasto en EUR sin tasa en febrero (tasa solo existe en enero? No, tasa en enero aplica a febrero, asi que ponemos tasa en febrero para probar enero sin tasa!)
            EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
                id: Uuid::new_v4(),
                cuenta_id: c1,
                tipo: TipoMovimiento::Gasto,
                monto: Monto::nuevo(Decimal::from(20), eur).unwrap(),
                fecha: NaiveDate::from_ymd_opt(2026, 2, 10).unwrap(),
                categoria_id: "cat-comida".to_string(),
                descripcion: "Almuerzo".to_string(),
                timestamp: ts,
                dispositivo_origen: "dev".to_string(),
            }),
        ];

        // Tasa EUR->USD solo desde 2026-02-01 (enero falta tasa para el ingreso en EUR)
        let tasas = vec![tasa_ejemplo(
            "EUR",
            "USD",
            NaiveDate::from_ymd_opt(2026, 2, 1).unwrap(),
            Decimal::new(12, 1), // 1.2
        )];

        let usd_dto = MonedaDto {
            codigo: "USD".to_string(),
            nombre: "Dolar".to_string(),
            simbolo: "$".to_string(),
            decimales: 2,
            es_de_fabrica: true,
        };

        let (meses, hay_datos) = proyectar_evolucion_mensual(
            &eventos,
            &tasas,
            &usd_dto,
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            NaiveDate::from_ymd_opt(2026, 2, 28).unwrap(),
            None,
        )
        .unwrap();

        assert!(hay_datos);
        assert_eq!(meses.len(), 2);
        // Enero: ingreso sin tasa -> None, gasto de grupo en USD -> Some(30.00), neto -> None
        assert_eq!(meses[0].ingresos, None);
        assert_eq!(meses[0].gastos, Some(Decimal::new(3000, 2)));
        assert_eq!(meses[0].resultado_neto, None);
        assert_eq!(meses[0].tasas_faltantes, vec!["EUR/USD".to_string()]);
        // Febrero: 0 ingreso, 20 EUR * 1.2 = 24.00 gasto, neto = -24.00
        assert_eq!(meses[1].ingresos, Some(Decimal::new(0, 2)));
        assert_eq!(meses[1].gastos, Some(Decimal::new(2400, 2)));
        assert_eq!(meses[1].resultado_neto, Some(Decimal::new(-2400, 2)));
    }
}
