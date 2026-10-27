use crate::{
    dtos::TasaHistorialDto, errores::validacion, puertos::RepositorioLibro, ErrorAplicacion,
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

        Ok(tasas)
    }
}
