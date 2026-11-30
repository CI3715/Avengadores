use crate::{
    dtos::TasaHistorialDto,
    errores::validacion,
    puertos::RepositorioLibro,
    soporte_entrega4::{catalogo, formatear_decimal},
    ErrorAplicacion,
};

use super::registrar_tasa::tasa_dto;

pub struct ListarTasasUseCase<'a, R: RepositorioLibro> {
    pub repo: &'a R,
}

impl<'a, R: RepositorioLibro> ListarTasasUseCase<'a, R> {
    pub fn nuevo(repo: &'a R) -> Self {
        Self { repo }
    }

    pub fn ejecutar(&self, par: Option<&str>) -> Result<Vec<TasaHistorialDto>, ErrorAplicacion> {
        let activas: std::collections::HashSet<_> = self
            .repo
            .listar_tasas_activas()?
            .into_iter()
            .map(|tasa| tasa.id)
            .collect();

        let mut tasas: Vec<_> = self
            .repo
            .listar_tasas_registradas()?
            .into_iter()
            .map(|tasa| {
                let eliminada = !activas.contains(&tasa.id);

                TasaHistorialDto {
                    tasa: tasa_dto(tasa),
                    eliminada,
                    valor_formateado: None,
                    variacion_formateada: None,
                    variacion_sube: None,
                }
            })
            .collect();

        if let Some(par) = par {
            let normalizado = par.replace("->", "/").replace('-', "/");
            let partes: Vec<_> = normalizado.split('/').map(str::trim).collect();

            if partes.len() != 2 || partes.iter().any(|c| c.is_empty()) {
                return Err(validacion("par", "Usa un par como USD/VES"));
            }

            let origen = partes[0].to_uppercase();
            let destino = partes[1].to_uppercase();

            tasas.retain(|registro| {
                let tasa = &registro.tasa;

                (tasa.moneda_origen == origen && tasa.moneda_destino == destino)
                    || (tasa.moneda_origen == destino && tasa.moneda_destino == origen)
            });
        }

        tasas.sort_by(|a, b| {
            b.tasa
                .fecha
                .cmp(&a.tasa.fecha)
                .then(b.tasa.fecha_registro.cmp(&a.tasa.fecha_registro))
                .then(b.tasa.id.cmp(&a.tasa.id))
        });

        let monedas = catalogo(self.repo).unwrap_or_default();

        for i in 0..tasas.len() {
            let (origen, destino, valor, fuente) = {
                let t = &tasas[i].tasa;
                (
                    t.moneda_origen.clone(),
                    t.moneda_destino.clone(),
                    t.valor,
                    t.fuente.trim().to_lowercase(),
                )
            };

            let simbolo = monedas
                .iter()
                .find(|m| m.codigo == destino)
                .map(|m| m.simbolo.as_str())
                .unwrap_or(&destino);

            tasas[i].valor_formateado = Some(format!("{} {}", simbolo, formatear_decimal(valor)));

            let anterior = tasas[i + 1..].iter().find(|t| {
                !t.eliminada
                    && t.tasa.moneda_origen == origen
                    && t.tasa.moneda_destino == destino
                    && t.tasa.fuente.trim().to_lowercase() == fuente
            });

            if let Some(ant) = anterior {
                let valor_ant = ant.tasa.valor;
                if valor_ant > rust_decimal::Decimal::ZERO {
                    let diff = valor - valor_ant;
                    let pct = (diff / valor_ant * rust_decimal::Decimal::from(100)).round_dp(2);
                    let sube = diff >= rust_decimal::Decimal::ZERO;
                    let signo = if sube { "+" } else { "-" };
                    let diff_fmt = formatear_decimal(diff.abs());
                    let pct_fmt = format!("{:.2}", pct.abs()).replace('.', ",");
                    tasas[i].variacion_formateada =
                        Some(format!("{}{} ({} %)", signo, diff_fmt, pct_fmt));
                    tasas[i].variacion_sube = Some(sube);
                }
            }
        }

        Ok(tasas)
    }
}
