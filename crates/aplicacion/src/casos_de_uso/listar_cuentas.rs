use std::collections::{BTreeMap, HashSet};
use dominio::{Cuenta, EventoLibro, Monto};
use crate::dtos::{cuenta_a_dto, formatear_monto, SubtotalMonedaDto};
use crate::dtos::ResumenCuentasDto;
use crate::errores::ErrorAplicacion;
use crate::puertos::RepositorioLibro;

/// Caso de uso ListarCuentas (RF-LIB-01, INV-02)
/// Proyecta los eventos del libro y calcula los subtotales separados por moneda.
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
        for evento in self.repo.listar_eventos()? {
            // Aplicar dos veces el mismo evento no duplica cuentas ni saldos (INV-13).
            if !vistos.insert(evento.id()) { continue; }
            match evento {
                EventoLibro::CuentaCreada(e) => {
                    Monto::nuevo(e.saldo_inicial, e.moneda)?;
                    let cuenta = Cuenta::nueva(e.cuenta_id, e.nombre, e.tipo, e.moneda, e.saldo_inicial)?;
                    if let Some(anterior) = cuentas.get(&cuenta.id) {
                        if anterior != &cuenta {
                            return Err(ErrorAplicacion::Repositorio(
                                "El libro contiene creaciones incompatibles de una misma cuenta".into()));
                        }
                    } else { cuentas.insert(cuenta.id, cuenta); }
                }
                _ => {}
            }
        }
        let mut cuentas: Vec<_> = cuentas.into_values().collect();
        cuentas.sort_by(|a, b| a.nombre.to_lowercase().cmp(&b.nombre.to_lowercase())
            .then(a.id.cmp(&b.id)));
        let mut totales: BTreeMap<String, Monto> = BTreeMap::new();
        for cuenta in &cuentas {
            let monto = Monto::nuevo(cuenta.saldo_actual, cuenta.moneda)?;
            let codigo = cuenta.moneda.as_str().to_string();
            if let Some(total) = totales.get_mut(&codigo) {
                // checked_add evita un panic si se excede la capacidad del decimal.
                total.cantidad = total.cantidad.checked_add(monto.cantidad)
                    .ok_or_else(|| ErrorAplicacion::Repositorio("Subtotal fuera de rango".into()))?;
            } else { totales.insert(codigo, monto); }
        }
        Ok(ResumenCuentasDto {
            cuentas: cuentas.iter().map(cuenta_a_dto).collect(),
            subtotales: totales.into_iter().map(|(moneda, monto)| SubtotalMonedaDto {
                moneda, simbolo: monto.moneda.simbolo().into(), total: monto.cantidad,
                total_formateado: formatear_monto(monto.cantidad, monto.moneda),
            }).collect(),
        })
    }
}
