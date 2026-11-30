use crate::dtos::{
    cuenta_a_dto, formatear_monto, DistribucionMonedaDto, ParticipacionCuentaDto,
    ResumenCuentasDto, SubtotalMonedaDto,
};
use crate::errores::ErrorAplicacion;
use crate::puertos::RepositorioLibro;
use crate::soporte_entrega4::catalogo;
use dominio::{calcular_saldo_cuenta, Cuenta, EventoLibro, Monto};
use rust_decimal::Decimal;
use std::collections::{BTreeMap, HashSet};

/// Caso de uso ListarCuentas (RF-LIB-01, INV-02, INV-05)
/// Proyecta los eventos del libro, calcula el saldo actual de cada cuenta a partir
/// de sus movimientos/ajustes y calcula los subtotales separados por moneda.
pub struct ListarCuentasUseCase<'a, R: RepositorioLibro> {
    pub repo: &'a R,
}

impl<'a, R: RepositorioLibro> ListarCuentasUseCase<'a, R> {
    pub fn nuevo(repo: &'a R) -> Self {
        Self { repo }
    }

    pub fn ejecutar(&self) -> Result<ResumenCuentasDto, ErrorAplicacion> {
        let mut vistos = HashSet::new();
        let mut cuentas = BTreeMap::new();
        let eventos = self.repo.listar_eventos()?;

        // Asegura que las monedas personalizadas estén registradas en memoria con su símbolo y decimales reales
        let _ = catalogo(self.repo);

        for evento in &eventos {
            // Aplicar dos veces el mismo evento no duplica cuentas ni saldos (INV-13).
            if !vistos.insert(evento.id()) {
                continue;
            }
            if let EventoLibro::CuentaCreada(e) = evento {
                Monto::nuevo(e.saldo_inicial, e.moneda)?;
                let cuenta = Cuenta::nueva(
                    e.cuenta_id,
                    e.nombre.clone(),
                    e.tipo,
                    e.moneda,
                    e.saldo_inicial,
                )?;
                if let Some(anterior) = cuentas.get(&cuenta.id) {
                    if anterior != &cuenta {
                        return Err(ErrorAplicacion::Repositorio(
                            "El libro contiene creaciones incompatibles de una misma cuenta".into(),
                        ));
                    }
                } else {
                    cuentas.insert(cuenta.id, cuenta);
                }
            }
        }

        // Proyectar el saldo actual exacto de cada cuenta a partir de sus movimientos y ajustes (INV-05, RF-LIB-09)
        for cuenta in cuentas.values_mut() {
            cuenta.saldo_actual =
                calcular_saldo_cuenta(cuenta.id, cuenta.saldo_inicial, cuenta.moneda, &eventos)?;
        }

        let mut cuentas: Vec<_> = cuentas.into_values().collect();
        cuentas.sort_by(|a, b| {
            a.nombre
                .to_lowercase()
                .cmp(&b.nombre.to_lowercase())
                .then(a.id.cmp(&b.id))
        });
        let mut totales: BTreeMap<String, Monto> = BTreeMap::new();
        for cuenta in &cuentas {
            let monto = Monto::nuevo(cuenta.saldo_actual, cuenta.moneda)?;
            let codigo = cuenta.moneda.as_str().to_string();
            if let Some(total) = totales.get_mut(&codigo) {
                // checked_add evita un panic si se excede la capacidad del decimal.
                total.cantidad = total.cantidad.checked_add(monto.cantidad).ok_or_else(|| {
                    ErrorAplicacion::Repositorio("Subtotal fuera de rango".into())
                })?;
            } else {
                totales.insert(codigo, monto);
            }
        }
        let mut distribucion = Vec::new();
        for codigo in totales.keys() {
            let cuentas_positivas: Vec<(&Cuenta, Decimal)> = cuentas
                .iter()
                .filter(|c| c.moneda.as_str() == codigo && c.saldo_actual > Decimal::ZERO)
                .map(|c| (c, c.saldo_actual))
                .collect();

            let suma_positiva: Decimal = cuentas_positivas.iter().map(|(_, s)| *s).sum();
            if suma_positiva > Decimal::ZERO && !cuentas_positivas.is_empty() {
                let mut participaciones = Vec::new();
                let mut suma_porcentajes = Decimal::ZERO;
                let mut max_idx = 0;
                let mut max_saldo = Decimal::ZERO;

                for (idx, (c, saldo)) in cuentas_positivas.iter().enumerate() {
                    if *saldo > max_saldo {
                        max_saldo = *saldo;
                        max_idx = idx;
                    }
                    let pct = (*saldo / suma_positiva * Decimal::from(100)).round_dp(1);
                    suma_porcentajes += pct;
                    participaciones.push((c.id.to_string(), pct));
                }

                let residuo = Decimal::from(100) - suma_porcentajes;
                if !residuo.is_zero() && !participaciones.is_empty() {
                    participaciones[max_idx].1 += residuo;
                }

                let mut cuentas_dto = Vec::new();
                for (id, pct) in participaciones {
                    let pct_str = format!("{:.1}", pct);
                    let pct_formateado = format!(
                        "{},{} %",
                        pct.trunc(),
                        (pct.fract().abs() * Decimal::from(10)).trunc()
                    );
                    cuentas_dto.push(ParticipacionCuentaDto {
                        cuenta_id: id,
                        porcentaje: pct_str,
                        porcentaje_formateado: pct_formateado,
                    });
                }

                distribucion.push(DistribucionMonedaDto {
                    moneda: codigo.clone(),
                    cuentas: cuentas_dto,
                });
            }
        }

        Ok(ResumenCuentasDto {
            cuentas: cuentas.iter().map(cuenta_a_dto).collect(),
            subtotales: totales
                .into_iter()
                .map(|(moneda, monto)| SubtotalMonedaDto {
                    moneda,
                    simbolo: monto.moneda.simbolo().into(),
                    total: monto.cantidad,
                    total_formateado: formatear_monto(monto.cantidad, monto.moneda),
                })
                .collect(),
            distribucion: if distribucion.is_empty() {
                None
            } else {
                Some(distribucion)
            },
        })
    }
}
