use std::collections::BTreeMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::{
    dtos::{CuentaPatrimonioDto, PatrimonioDto, SubtotalMonedaDto, TasaUtilizadaDto},
    errores::validacion,
    puertos::{Reloj, RepositorioLibro},
    soporte_entrega4::{catalogo, formatear, tasa_vigente},
    ErrorAplicacion,
};

pub struct ConsultarPatrimonioUseCase<'a, R: RepositorioLibro> {
    pub repo: &'a R,
    reloj: Option<&'a dyn Reloj>,
}

impl<'a, R: RepositorioLibro> ConsultarPatrimonioUseCase<'a, R> {
    pub fn nuevo(repo: &'a R) -> Self {
        Self { repo, reloj: None }
    }

    pub fn con_reloj(mut self, reloj: &'a dyn Reloj) -> Self {
        self.reloj = Some(reloj);
        self
    }

    pub fn ejecutar(
        &self,
        fecha_consulta: Option<NaiveDate>,
    ) -> Result<PatrimonioDto, ErrorAplicacion> {
        let fecha = match fecha_consulta {
            Some(fecha) => fecha,
            None => self
                .reloj
                .ok_or_else(|| {
                    validacion("fecha", "Proporciona una fecha o configura el puerto Reloj")
                })?
                .ahora()
                .date_naive(),
        };

        let monedas = catalogo(self.repo)?;
        let base = self.repo.obtener_moneda_base()?;

        let moneda_base = monedas
            .iter()
            .find(|moneda| moneda.codigo == base)
            .ok_or_else(|| validacion("moneda_base", "La moneda base no pertenece al catálogo"))?;

        let mut cuentas = Vec::new();
        let mut totales = BTreeMap::new();

        for (cuenta, saldo) in self.repo.obtener_saldos_cuentas_a_fecha(fecha)? {
            let codigo = cuenta.moneda.as_str().to_string();

            let moneda = monedas
                .iter()
                .find(|moneda| moneda.codigo == codigo)
                .ok_or_else(|| {
                    validacion("moneda", "Una cuenta usa una moneda fuera del catálogo")
                })?;

            let total = totales.entry(codigo.clone()).or_insert(Decimal::ZERO);

            *total = total
                .checked_add(saldo)
                .ok_or_else(|| validacion("saldo", "Subtotal fuera de rango"))?;

            cuentas.push(CuentaPatrimonioDto {
                cuenta_id: cuenta.id.to_string(),
                nombre: cuenta.nombre,
                moneda: codigo,
                simbolo_moneda: moneda.simbolo.clone(),
                saldo,
                saldo_formateado: formatear(saldo, &moneda.simbolo, moneda.decimales),
            });
        }

        cuentas.sort_by(|a, b| {
            a.nombre
                .to_lowercase()
                .cmp(&b.nombre.to_lowercase())
                .then(a.cuenta_id.cmp(&b.cuenta_id))
        });

        let subtotales: Vec<_> = totales
            .into_iter()
            .map(
                |(codigo, total)| -> Result<SubtotalMonedaDto, ErrorAplicacion> {
                    let moneda = monedas
                        .iter()
                        .find(|moneda| moneda.codigo == codigo)
                        .ok_or_else(|| validacion("moneda", "Subtotal fuera del catálogo"))?;

                    Ok(SubtotalMonedaDto {
                        moneda: codigo,
                        simbolo: moneda.simbolo.clone(),
                        total,
                        total_formateado: formatear(total, &moneda.simbolo, moneda.decimales),
                    })
                },
            )
            .collect::<Result<Vec<_>, _>>()?;

        let tasas = self.repo.listar_tasas_activas()?;
        let mut acumulado = Decimal::ZERO;
        let mut utilizadas = Vec::new();
        let mut faltantes = Vec::new();

        for subtotal in &subtotales {
            let convertido = if subtotal.moneda == base {
                subtotal.total
            } else if let Some((tasa, inversa)) =
                tasa_vigente(tasas.clone(), &subtotal.moneda, &base, fecha)
            {
                let convertido = if inversa {
                    subtotal.total.checked_div(tasa.valor)
                } else {
                    subtotal.total.checked_mul(tasa.valor)
                }
                .ok_or_else(|| validacion("valor", "Conversión fuera del rango decimal"))?;

                let factor = if inversa {
                    Decimal::ONE.checked_div(tasa.valor)
                } else {
                    Some(tasa.valor)
                }
                .ok_or_else(|| validacion("valor", "Factor fuera del rango decimal"))?;

                utilizadas.push(TasaUtilizadaDto {
                    par: format!("1 {} = {} {}", subtotal.moneda, factor, base),
                    valor: factor,
                    fecha: tasa.fecha,
                    fuente: tasa.fuente,
                    es_inversa: inversa,
                });

                convertido
            } else {
                faltantes.push(format!(
                    "Falta una tasa de {} a {} con fecha igual o anterior al {}",
                    subtotal.moneda, base, fecha
                ));

                continue;
            };

            acumulado = acumulado
                .checked_add(convertido)
                .ok_or_else(|| validacion("patrimonio", "El patrimonio excede el rango decimal"))?;
        }

        let (total, formateado, aviso) = if faltantes.is_empty() {
            let redondeado = acumulado.round_dp(u32::from(moneda_base.decimales));

            (
                Some(redondeado),
                Some(formatear(
                    redondeado,
                    &moneda_base.simbolo,
                    moneda_base.decimales,
                )),
                None,
            )
        } else {
            (None, None, Some(faltantes.join(". ")))
        };

        Ok(PatrimonioDto {
            fecha_consulta: fecha,
            moneda_base: base,
            cuentas,
            subtotales,
            tasas_utilizadas: utilizadas,
            total_consolidado: total,
            total_consolidado_formateado: formateado,
            tasa_faltante_aviso: aviso,
        })
    }
}
