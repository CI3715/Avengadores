use std::borrow::Cow;

use dominio::EventoLibro;

use crate::{
    casos_de_uso::exportar_libro::FORMATO_EXPORTACION_V1,
    dtos::{ImportarLibroDto, ResumenImportacionDto},
    errores::{validacion, ErrorAplicacion},
    puertos::{CifradorRespaldo, RepositorioImportacion},
};

const MSG_ERROR_ARCHIVO_O_FRASE: &str = "Frase de paso incorrecta o archivo dañado";

pub struct ImportarLibroUseCase<'a, R: RepositorioImportacion> {
    pub repo: &'a mut R,
    pub cifrador: Option<&'a dyn CifradorRespaldo>,
}

impl<'a, R: RepositorioImportacion> ImportarLibroUseCase<'a, R> {
    pub fn nuevo(repo: &'a mut R) -> Self {
        Self {
            repo,
            cifrador: None,
        }
    }

    pub fn con_cifrador(mut self, cifrador: &'a dyn CifradorRespaldo) -> Self {
        self.cifrador = Some(cifrador);
        self
    }

    pub fn ejecutar(
        &mut self,
        dto: ImportarLibroDto,
    ) -> Result<ResumenImportacionDto, ErrorAplicacion> {
        if dto.bytes.is_empty() {
            return Err(validacion("archivo", "El archivo de respaldo está vacío"));
        }

        let esta_cifrado = self
            .cifrador
            .map(|c| c.esta_cifrado(&dto.bytes))
            .unwrap_or_else(|| dto.bytes.starts_with(b"CCBK"));

        let bytes_en_claro: Cow<'_, [u8]> = if esta_cifrado {
            let passphrase = dto.frase_de_paso.as_deref().ok_or_else(|| {
                validacion(
                    "frase_de_paso",
                    "El archivo está cifrado. Ingresa la frase de paso para descifrarlo.",
                )
            })?;

            let cifrador = self
                .cifrador
                .ok_or_else(|| validacion("cifrador", "No hay motor de cifrado configurado."))?;

            if passphrase.trim().is_empty() {
                return Err(validacion("archivo", MSG_ERROR_ARCHIVO_O_FRASE));
            }

            Cow::Owned(cifrador.descifrar(&dto.bytes, passphrase)?)
        } else {
            Cow::Borrowed(&dto.bytes)
        };

        let texto = std::str::from_utf8(&bytes_en_claro)
            .map_err(|_| validacion("archivo", MSG_ERROR_ARCHIVO_O_FRASE))?;

        let mut eventos = parsear_ndjson(texto)?;
        dominio::ordenar_eventos_canonicamente(&mut eventos);

        let resumen = self.repo.aplicar_importacion_transaccional(&eventos)?;

        for moneda in self.repo.listar_monedas_personalizadas()? {
            dominio::moneda::registrar_moneda_personalizada(
                &moneda.codigo,
                &moneda.simbolo,
                moneda.decimales,
            );
        }

        Ok(resumen)
    }
}

fn parsear_ndjson(texto: &str) -> Result<Vec<EventoLibro>, ErrorAplicacion> {
    let normalizado = texto.replace("\r\n", "\n");
    let sin_ultimo_salto = normalizado.strip_suffix('\n').unwrap_or(&normalizado);
    let mut lineas = sin_ultimo_salto.split('\n');

    let cabecera = lineas
        .next()
        .ok_or_else(|| validacion("archivo", "El archivo de respaldo está vacío"))?;

    let cantidad_esperada = validar_cabecera(cabecera)?;

    let mut eventos = Vec::with_capacity(cantidad_esperada);
    for (idx, linea) in lineas.enumerate() {
        let evento: EventoLibro = serde_json::from_str(linea).map_err(|e| {
            validacion(
                "archivo",
                format!("Línea {} inválida en respaldo NDJSON: {}", idx + 2, e),
            )
        })?;
        eventos.push(evento);
    }

    if eventos.len() != cantidad_esperada {
        return Err(validacion(
            "archivo",
            format!(
                "Cantidad de eventos no coincide con la cabecera: esperados {}, encontrados {}",
                cantidad_esperada,
                eventos.len()
            ),
        ));
    }

    Ok(eventos)
}

fn validar_cabecera(cabecera: &str) -> Result<usize, ErrorAplicacion> {
    let partes: Vec<&str> = cabecera.split('|').collect();
    if partes.len() != 3 {
        return Err(validacion("archivo", MSG_ERROR_ARCHIVO_O_FRASE));
    }

    let version = partes[0];
    if version != FORMATO_EXPORTACION_V1 && version != "CC_BACKUP_V1" {
        if version.starts_with("CC_EXPORT_V") || version.starts_with("CC_BACKUP_V") {
            return Err(validacion(
                "archivo",
                format!("Versión de formato de respaldo no soportada: {}", version),
            ));
        }
        return Err(validacion("archivo", MSG_ERROR_ARCHIVO_O_FRASE));
    }

    chrono::DateTime::parse_from_rfc3339(partes[1])
        .map_err(|_| validacion("archivo", "Cabecera de respaldo con fecha inválida"))?;

    partes[2].parse::<usize>().map_err(|_| {
        validacion(
            "archivo",
            "Cabecera de respaldo con cantidad de eventos inválida",
        )
    })
}
