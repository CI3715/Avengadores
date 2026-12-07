// Funciones puras de soporte para informes de Entrega 10 (co-creación con `pi` · ADR-17).
// Reemplazables directamente con la salida generada por `pi` en el servidor institucional.

use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;

pub fn generar_cierres_mensuales(desde: NaiveDate, hasta: NaiveDate) -> Vec<NaiveDate> {
    let mut result = Vec::new();

    if desde > hasta {
        return result;
    }

    let mut fecha_actual = desde;

    while fecha_actual <= hasta {
        let ultimo_dia_del_mes = obtener_ultimo_dia_del_mes(fecha_actual);

        let cierre_mensual = if ultimo_dia_del_mes > hasta {
            hasta
        } else {
            ultimo_dia_del_mes
        };

        result.push(cierre_mensual);

        fecha_actual = obtener_primer_dia_siguiente_mes(fecha_actual);

        if fecha_actual > hasta {
            break;
        }
    }

    result
}

fn obtener_ultimo_dia_del_mes(fecha: NaiveDate) -> NaiveDate {
    let primer_dia_siguiente_mes = obtener_primer_dia_siguiente_mes(fecha);
    primer_dia_siguiente_mes.pred_opt().unwrap()
}

fn obtener_primer_dia_siguiente_mes(fecha: NaiveDate) -> NaiveDate {
    let year = fecha.year();
    let month = fecha.month();

    if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1).unwrap()
    }
}

pub fn buscar_tasa_binaria(
    tasas_ordenadas: &[(NaiveDate, Decimal)],
    fecha: NaiveDate,
) -> Option<Decimal> {
    let index = tasas_ordenadas.partition_point(|&(d, _)| d <= fecha);

    if index > 0 {
        Some(tasas_ordenadas[index - 1].1)
    } else {
        None
    }
}

pub fn clasificar_flujo_mensual(
    es_ingreso: bool,
    es_gasto: bool,
    monto_base: Decimal,
) -> (Decimal, Decimal) {
    if es_ingreso && !es_gasto {
        (monto_base, Decimal::ZERO)
    } else if !es_ingreso && es_gasto {
        (Decimal::ZERO, monto_base)
    } else {
        (Decimal::ZERO, Decimal::ZERO)
    }
}

pub fn calcular_neto_opcional(
    ingresos: Option<Decimal>,
    gastos: Option<Decimal>,
) -> Option<Decimal> {
    match (ingresos, gastos) {
        (Some(ingreso), Some(gasto)) => ingreso.checked_sub(gasto),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_un_mes_completo() {
        let desde = NaiveDate::from_ymd_opt(2023, 5, 1).unwrap();
        let hasta = NaiveDate::from_ymd_opt(2023, 5, 31).unwrap();
        let resultado = generar_cierres_mensuales(desde, hasta);
        assert_eq!(resultado.len(), 1);
        assert_eq!(resultado[0], NaiveDate::from_ymd_opt(2023, 5, 31).unwrap());
    }

    #[test]
    fn test_multiples_meses() {
        let desde = NaiveDate::from_ymd_opt(2023, 1, 15).unwrap();
        let hasta = NaiveDate::from_ymd_opt(2023, 3, 10).unwrap();
        let resultado = generar_cierres_mensuales(desde, hasta);
        assert_eq!(resultado.len(), 3);
        assert_eq!(resultado[0], NaiveDate::from_ymd_opt(2023, 1, 31).unwrap());
        assert_eq!(resultado[1], NaiveDate::from_ymd_opt(2023, 2, 28).unwrap());
        assert_eq!(resultado[2], NaiveDate::from_ymd_opt(2023, 3, 10).unwrap());
    }

    #[test]
    fn test_anio_bisiesto() {
        let desde = NaiveDate::from_ymd_opt(2024, 2, 1).unwrap();
        let hasta = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
        let resultado = generar_cierres_mensuales(desde, hasta);
        assert_eq!(resultado.len(), 1);
        assert_eq!(resultado[0], NaiveDate::from_ymd_opt(2024, 2, 29).unwrap());
    }

    #[test]
    fn test_tasa_mas_reciente() {
        let tasas = vec![
            (
                NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
                Decimal::new(5, 2),
            ),
            (
                NaiveDate::from_ymd_opt(2023, 6, 1).unwrap(),
                Decimal::new(7, 2),
            ),
            (
                NaiveDate::from_ymd_opt(2023, 12, 1).unwrap(),
                Decimal::new(9, 2),
            ),
        ];

        let resultado = buscar_tasa_binaria(&tasas, NaiveDate::from_ymd_opt(2023, 8, 1).unwrap());
        assert_eq!(resultado, Some(Decimal::new(7, 2)));
    }

    #[test]
    fn test_fecha_exacta() {
        let tasas = vec![
            (
                NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
                Decimal::new(5, 2),
            ),
            (
                NaiveDate::from_ymd_opt(2023, 6, 1).unwrap(),
                Decimal::new(7, 2),
            ),
            (
                NaiveDate::from_ymd_opt(2023, 12, 1).unwrap(),
                Decimal::new(9, 2),
            ),
        ];

        let resultado = buscar_tasa_binaria(&tasas, NaiveDate::from_ymd_opt(2023, 6, 1).unwrap());
        assert_eq!(resultado, Some(Decimal::new(7, 2)));
    }

    #[test]
    fn test_fecha_muy_antigua() {
        let tasas = vec![
            (
                NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
                Decimal::new(5, 2),
            ),
            (
                NaiveDate::from_ymd_opt(2023, 6, 1).unwrap(),
                Decimal::new(7, 2),
            ),
            (
                NaiveDate::from_ymd_opt(2023, 12, 1).unwrap(),
                Decimal::new(9, 2),
            ),
        ];

        let resultado = buscar_tasa_binaria(&tasas, NaiveDate::from_ymd_opt(2022, 1, 1).unwrap());
        assert_eq!(resultado, None);
    }

    #[test]
    fn test_clasificar_flujo_mensual_ingreso() {
        let resultado = clasificar_flujo_mensual(true, false, Decimal::new(1000, 1));
        assert_eq!(resultado, (Decimal::new(1000, 1), Decimal::ZERO));
    }

    #[test]
    fn test_clasificar_flujo_mensual_gasto() {
        let resultado = clasificar_flujo_mensual(false, true, Decimal::new(500, 1));
        assert_eq!(resultado, (Decimal::ZERO, Decimal::new(500, 1)));
    }

    #[test]
    fn test_calculo_neto_con_valores_validos() {
        let ingresos = Some(Decimal::new(100000, 2));
        let gastos = Some(Decimal::new(30000, 2));
        let resultado = calcular_neto_opcional(ingresos, gastos);
        assert_eq!(resultado, Some(Decimal::new(70000, 2)));
    }

    #[test]
    fn test_calculo_neto_con_valores_nulos() {
        let resultado = calcular_neto_opcional(None, None);
        assert_eq!(resultado, None);

        let resultado = calcular_neto_opcional(Some(Decimal::new(100000, 2)), None);
        assert_eq!(resultado, None);

        let resultado = calcular_neto_opcional(None, Some(Decimal::new(30000, 2)));
        assert_eq!(resultado, None);
    }
}
