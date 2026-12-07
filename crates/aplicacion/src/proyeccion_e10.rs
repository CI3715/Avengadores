use std::collections::HashMap;

use chrono::NaiveDate;
use dominio::{ErrorDominio, TasaRegistrada};
use rust_decimal::Decimal;

use crate::{
    errores::{validacion, ErrorAplicacion},
    soporte_informes_pi::buscar_tasa_binaria,
};

/// Índice en memoria para resolver tasas de cambio en O(log T) por par de monedas.
#[allow(dead_code)]
pub(crate) struct IndiceTasas {
    pares: HashMap<(String, String), Vec<(NaiveDate, Decimal)>>,
}

#[allow(dead_code)]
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
}
