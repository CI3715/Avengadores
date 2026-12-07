// Función cocreada con pi y revisada para la Entrega 10.
use chrono::{Datelike, Months, NaiveDate};

pub fn validar_rango_fechas_informe(
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    hoy: NaiveDate,
) -> Result<(NaiveDate, NaiveDate), String> {
    let hasta = hasta.unwrap_or(hoy);

    let desde = match desde {
        Some(fecha) => fecha,
        None => {
            let primer_dia = NaiveDate::from_ymd_opt(hasta.year(), hasta.month(), 1)
                .ok_or("Fecha inválida al calcular el primer día del mes")?;

            primer_dia
                .checked_sub_months(Months::new(11))
                .ok_or("Error al calcular la fecha inicial retrocediendo 11 meses")?
        }
    };

    if desde > hasta {
        return Err("La fecha inicial debe ser anterior o igual a la final.".to_string());
    }

    Ok((desde, hasta))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sin_fechas_usa_ventana_de_doce_meses() {
        let hoy = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();

        assert_eq!(
            validar_rango_fechas_informe(None, None, hoy).unwrap(),
            (NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(), hoy),
        );
    }

    #[test]
    fn sin_desde_calcula_desde_hasta() {
        let hoy = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let hasta = NaiveDate::from_ymd_opt(2026, 3, 15).unwrap();

        assert_eq!(
            validar_rango_fechas_informe(None, Some(hasta), hoy).unwrap(),
            (NaiveDate::from_ymd_opt(2025, 4, 1).unwrap(), hasta),
        );
    }

    #[test]
    fn rechaza_desde_posterior_a_hasta() {
        let desde = NaiveDate::from_ymd_opt(2026, 3, 15).unwrap();
        let hasta = NaiveDate::from_ymd_opt(2026, 1, 15).unwrap();

        assert_eq!(
            validar_rango_fechas_informe(Some(desde), Some(hasta), hasta),
            Err("La fecha inicial debe ser anterior o igual a la final.".into()),
        );
    }
}
