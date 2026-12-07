// Funciones puras de soporte para informes de Entrega 10 (co-creación con `pi` · ADR-17).
// Reemplazables directamente con la salida generada por `pi` en el servidor institucional.

use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;

/// Genera las fechas de cierre mensual entre `desde` y `hasta` inclusive.
/// El último punto usa `hasta` si `hasta` es anterior al último día de su mes.
pub fn generar_cierres_mensuales(desde: NaiveDate, hasta: NaiveDate) -> Vec<NaiveDate> {
    if desde > hasta {
        return Vec::new();
    }

    let mut cierres = Vec::new();
    let mut anio = desde.year();
    let mut mes = desde.month();

    loop {
        let (sig_anio, sig_mes) = if mes == 12 {
            (anio + 1, 1)
        } else {
            (anio, mes + 1)
        };
        let fin_mes = NaiveDate::from_ymd_opt(sig_anio, sig_mes, 1)
            .expect("primer día del mes siguiente válido")
            .pred_opt()
            .expect("fin de mes válido");

        let cierre = if fin_mes > hasta { hasta } else { fin_mes };
        cierres.push(cierre);

        if anio > hasta.year() || (anio == hasta.year() && mes >= hasta.month()) {
            break;
        }

        anio = sig_anio;
        mes = sig_mes;
    }

    cierres
}

/// Busca en O(log N) la tasa más reciente con fecha <= `fecha` en un slice ordenado ascendentemente.
pub fn buscar_tasa_binaria(
    tasas_ordenadas: &[(NaiveDate, Decimal)],
    fecha: NaiveDate,
) -> Option<Decimal> {
    let idx = tasas_ordenadas.partition_point(|(f, _)| *f <= fecha);
    if idx == 0 {
        None
    } else {
        Some(tasas_ordenadas[idx - 1].1)
    }
}

/// Clasifica un monto en moneda base como `(ingreso, gasto)`, excluyendo transferencias.
pub fn clasificar_flujo_mensual(
    es_ingreso: bool,
    es_gasto: bool,
    monto_base: Decimal,
) -> (Decimal, Decimal) {
    if es_ingreso {
        (monto_base, Decimal::ZERO)
    } else if es_gasto {
        (Decimal::ZERO, monto_base)
    } else {
        (Decimal::ZERO, Decimal::ZERO)
    }
}

/// Calcula `ingresos - gastos` usando `checked_sub` solo cuando ambas series tienen valor.
pub fn calcular_neto_opcional(
    ingresos: Option<Decimal>,
    gastos: Option<Decimal>,
) -> Option<Decimal> {
    match (ingresos, gastos) {
        (Some(i), Some(g)) => i.checked_sub(g),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cierres_mensuales_incluye_bisiesto_y_topa_hasta() {
        let desde = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();
        let hasta = NaiveDate::from_ymd_opt(2024, 3, 10).unwrap();
        let cierres = generar_cierres_mensuales(desde, hasta);
        assert_eq!(
            cierres,
            vec![
                NaiveDate::from_ymd_opt(2024, 1, 31).unwrap(),
                NaiveDate::from_ymd_opt(2024, 2, 29).unwrap(),
                NaiveDate::from_ymd_opt(2024, 3, 10).unwrap(),
            ]
        );
    }

    #[test]
    fn buscar_tasa_binaria_encuentra_vigente_y_none_si_anterior() {
        let tasas = vec![
            (
                NaiveDate::from_ymd_opt(2026, 1, 10).unwrap(),
                Decimal::new(365, 1),
            ),
            (
                NaiveDate::from_ymd_opt(2026, 1, 10).unwrap(),
                Decimal::new(370, 1),
            ),
            (
                NaiveDate::from_ymd_opt(2026, 2, 1).unwrap(),
                Decimal::new(400, 1),
            ),
        ];
        assert_eq!(
            buscar_tasa_binaria(&tasas, NaiveDate::from_ymd_opt(2026, 1, 5).unwrap()),
            None
        );
        assert_eq!(
            buscar_tasa_binaria(&tasas, NaiveDate::from_ymd_opt(2026, 1, 10).unwrap()),
            Some(Decimal::new(370, 1))
        );
        assert_eq!(
            buscar_tasa_binaria(&tasas, NaiveDate::from_ymd_opt(2026, 3, 1).unwrap()),
            Some(Decimal::new(400, 1))
        );
    }

    #[test]
    fn clasificar_flujo_y_neto_opcional() {
        assert_eq!(
            clasificar_flujo_mensual(true, false, Decimal::from(100)),
            (Decimal::from(100), Decimal::ZERO)
        );
        assert_eq!(
            clasificar_flujo_mensual(false, true, Decimal::from(45)),
            (Decimal::ZERO, Decimal::from(45))
        );
        assert_eq!(
            clasificar_flujo_mensual(false, false, Decimal::from(200)),
            (Decimal::ZERO, Decimal::ZERO)
        );
        assert_eq!(
            calcular_neto_opcional(Some(Decimal::from(100)), Some(Decimal::from(45))),
            Some(Decimal::from(55))
        );
        assert_eq!(calcular_neto_opcional(None, Some(Decimal::from(45))), None);
    }
}
