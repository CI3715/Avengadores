use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::casos_de_uso::ListarCuentasUseCase;
use crate::dtos::{CuentaPatrimonioDto, PatrimonioDto, TasaUtilizadaDto};
use crate::errores::ErrorAplicacion;
use crate::puertos::RepositorioLibro;

/// Caso de uso ConsultarPatrimonio (RF-CAM-04, ESC-01, ADR-09, INV-16)
/// Calcula el patrimonio consolidado en la moneda base del libro, resolviendo
/// tasas directas, tasas inversas (1 / tasa) y detectando tasas faltantes.
pub struct ConsultarPatrimonioUseCase<'a, R: RepositorioLibro> {
    pub repo: &'a R,
}

impl<'a, R: RepositorioLibro> ConsultarPatrimonioUseCase<'a, R> {
    pub fn nuevo(repo: &'a R) -> Self {
        Self { repo }
    }

    pub fn ejecutar(&self, fecha_consulta: Option<NaiveDate>) -> Result<PatrimonioDto, ErrorAplicacion> {
        let fecha = fecha_consulta.unwrap_or_else(|| chrono::Utc::now().date_naive());
        let moneda_base = self.repo.obtener_moneda_base()?;

        // 1. Obtener el estado actual de las cuentas y sus subtotales por moneda
        let resumen_cuentas = ListarCuentasUseCase::nuevo(self.repo).ejecutar()?;

        let cuentas_patrimonio: Vec<CuentaPatrimonioDto> = resumen_cuentas
            .cuentas
            .into_iter()
            .map(|c| CuentaPatrimonioDto {
                cuenta_id: c.id,
                nombre: c.nombre,
                moneda: c.moneda,
                simbolo_moneda: c.simbolo_moneda,
                saldo: c.saldo_actual,
                saldo_formateado: c.saldo_formateado,
            })
            .collect();

        let subtotales = resumen_cuentas.subtotales;

        // 2. Obtener tasas de cambio activas vigentes a la fecha de consulta
        let mut tasas_activas = self.repo.listar_tasas_activas()?;
        tasas_activas.retain(|t| t.fecha <= fecha);

        // Orden cronológico descendente por fecha y desempate por timestamp (ADR-09)
        tasas_activas.sort_by(|a, b| {
            b.fecha
                .cmp(&a.fecha)
                .then_with(|| b.timestamp.cmp(&a.timestamp))
        });

        // 3. Proceso de consolidación multimoneda (ADR-09 / The Exchange Flow)
        let mut total_acumulado = Decimal::ZERO;
        let mut tasas_utilizadas = Vec::new();
        let mut tasa_faltante: Option<String> = None;

        for sub in &subtotales {
            let sub_moneda = sub.moneda.trim().to_uppercase();
            let base_moneda = moneda_base.trim().to_uppercase();

            if sub_moneda == base_moneda {
                // Moneda idéntica a la moneda base: se suma 1:1
                total_acumulado += sub.total;
            } else if sub.total.is_zero() {
                // Saldo cero no requiere conversión ni bloquea cálculo
                continue;
            } else {
                // A. Buscar tasa directa: Origen = Moneda Cuenta, Destino = Moneda Base
                let tasa_directa = tasas_activas.iter().find(|t| {
                    t.moneda_origen.trim().to_uppercase() == sub_moneda
                        && t.moneda_destino.trim().to_uppercase() == base_moneda
                });

                if let Some(t) = tasa_directa {
                    let convertido = sub.total * t.valor;
                    total_acumulado += convertido;

                    tasas_utilizadas.push(TasaUtilizadaDto {
                        par: format!("1 {} = {} {}", sub_moneda, t.valor, base_moneda),
                        valor: t.valor,
                        fecha: t.fecha,
                        fuente: t.fuente.clone(),
                        es_inversa: false,
                    });
                } else {
                    // B. Buscar tasa inversa: Origen = Moneda Base, Destino = Moneda Cuenta
                    let tasa_inversa = tasas_activas.iter().find(|t| {
                        t.moneda_origen.trim().to_uppercase() == base_moneda
                            && t.moneda_destino.trim().to_uppercase() == sub_moneda
                    });

                    if let Some(t) = tasa_inversa {
                        if t.valor.is_zero() {
                            return Err(ErrorAplicacion::Validacion {
                                campo: "tasa",
                                mensaje: "Tasa de cambio no puede ser cero".into(),
                            });
                        }
                        // División exacta: subtotal / tasa.valor (ADR-09)
                        let convertido = sub.total / t.valor;
                        total_acumulado += convertido;

                        let valor_inverso = Decimal::ONE / t.valor;
                        tasas_utilizadas.push(TasaUtilizadaDto {
                            par: format!("1 {} = {} {} (inversa)", sub_moneda, valor_inverso.round_dp(6), base_moneda),
                            valor: valor_inverso,
                            fecha: t.fecha,
                            fuente: t.fuente.clone(),
                            es_inversa: true,
                        });
                    } else {
                        // C. Tasa Faltante detectada
                        tasa_faltante = Some(format!(
                            "No es posible calcular el patrimonio consolidado porque no se ha registrado una tasa de cambio para convertir [{}] a la moneda base {} (o su inversa). Por favor registre la tasa correspondiente.",
                            sub_moneda, base_moneda
                        ));
                        break;
                    }
                }
            }
        }

        let (total_consolidado, total_consolidado_formateado, tasa_faltante_aviso) =
            if let Some(aviso) = tasa_faltante {
                (None, None, Some(aviso))
            } else {
                let total_redondeado = total_acumulado.round_dp(2);
                (
                    Some(total_redondeado),
                    Some(format!("{} {}", total_redondeado, moneda_base)),
                    None,
                )
            };

        Ok(PatrimonioDto {
            fecha_consulta: fecha,
            moneda_base,
            cuentas: cuentas_patrimonio,
            subtotales,
            tasas_utilizadas,
            total_consolidado,
            total_consolidado_formateado,
            tasa_faltante_aviso,
        })
    }
}
