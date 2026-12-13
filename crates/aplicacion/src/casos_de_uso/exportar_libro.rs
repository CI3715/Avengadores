use chrono::SecondsFormat;

use crate::{
    dtos::{ConfigurarExportacionDto, ResultadoExportacionDto},
    errores::{validacion, ErrorAplicacion},
    puertos::{CifradorRespaldo, Reloj, RepositorioLibro},
};

pub const FORMATO_EXPORTACION_V1: &str = "CC_EXPORT_V1";

pub struct ExportarLibroUseCase<'a, R: RepositorioLibro> {
    pub repo: &'a R,
    pub reloj: &'a dyn Reloj,
    pub cifrador: Option<&'a dyn CifradorRespaldo>,
}

impl<'a, R: RepositorioLibro> ExportarLibroUseCase<'a, R> {
    pub fn nuevo(repo: &'a R, reloj: &'a dyn Reloj) -> Self {
        Self {
            repo,
            reloj,
            cifrador: None,
        }
    }

    pub fn con_cifrador(mut self, cifrador: &'a dyn CifradorRespaldo) -> Self {
        self.cifrador = Some(cifrador);
        self
    }

    pub fn ejecutar(
        &self,
        cfg: ConfigurarExportacionDto,
    ) -> Result<ResultadoExportacionDto, ErrorAplicacion> {
        if let Some(ref passphrase) = cfg.frase_de_paso {
            if passphrase.trim().is_empty() {
                return Err(validacion(
                    "frase_de_paso",
                    "La frase de paso no puede estar vacía si deseas cifrar el respaldo.",
                ));
            }
        }

        let mut eventos = self.repo.listar_eventos()?;
        dominio::ordenar_eventos_canonicamente(&mut eventos);
        let mut vistos = std::collections::HashSet::new();
        eventos.retain(|e| vistos.insert(e.id()));

        let cantidad_eventos = eventos.len();
        let fecha_exportacion = self
            .reloj
            .ahora()
            .to_rfc3339_opts(SecondsFormat::Secs, true);

        let mut ndjson = format!(
            "{}|{}|{}\n",
            FORMATO_EXPORTACION_V1, fecha_exportacion, cantidad_eventos
        );
        for evento in &eventos {
            let linea = serde_json::to_string(evento).map_err(|e| {
                ErrorAplicacion::Repositorio(format!("Error serializando evento a NDJSON: {}", e))
            })?;
            ndjson.push_str(&linea);
            ndjson.push('\n');
        }

        match cfg.frase_de_paso {
            Some(ref passphrase) => {
                let cifrador = self.cifrador.ok_or_else(|| {
                    validacion("cifrador", "No hay motor de cifrado configurado.")
                })?;
                let bytes = cifrador.cifrar(ndjson.as_bytes(), passphrase)?;
                Ok(ResultadoExportacionDto {
                    bytes,
                    cifrado: true,
                    cantidad_eventos,
                    fecha_exportacion,
                    formato_version: FORMATO_EXPORTACION_V1.to_string(),
                    advertencia: None,
                })
            }
            None => Ok(ResultadoExportacionDto {
                bytes: ndjson.into_bytes(),
                cifrado: false,
                cantidad_eventos,
                fecha_exportacion,
                formato_version: FORMATO_EXPORTACION_V1.to_string(),
                advertencia: Some(
                    "Copia de seguridad sin cifrado: el archivo contiene tu historial en texto plano legible. Guárdalo en un lugar seguro."
                        .to_string(),
                ),
            }),
        }
    }
}
