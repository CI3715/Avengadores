use dominio::{EventoLibro, MonedaCreada};

use crate::{
    dtos::{CrearMonedaDto, MonedaDto},
    errores::validacion,
    puertos::{GeneradorId, Reloj, RepositorioLibro},
    soporte_entrega4::catalogo,
    ErrorAplicacion,
};

pub struct GestionarMonedasUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> GestionarMonedasUseCase<'a, R, C, G> {
    pub fn nuevo(
        repo: &'a mut R,
        reloj: &'a C,
        generador_id: &'a G,
        dispositivo: impl Into<String>,
    ) -> Self {
        Self {
            repo,
            reloj,
            generador_id,
            dispositivo: dispositivo.into(),
        }
    }

    pub fn listar(&self) -> Result<Vec<MonedaDto>, ErrorAplicacion> {
        catalogo(self.repo)
    }

    pub fn crear(&mut self, dto: CrearMonedaDto) -> Result<MonedaDto, ErrorAplicacion> {
        if !(3..=5).contains(&dto.codigo.len())
            || !dto.codigo.bytes().all(|b| b.is_ascii_uppercase())
        {
            return Err(validacion(
                "codigo",
                "Usa entre 3 y 5 letras ASCII mayúsculas",
            ));
        }

        if dto.decimales > 8 {
            return Err(validacion(
                "decimales",
                "Los decimales deben estar entre 0 y 8",
            ));
        }

        let nombre = dto.nombre.trim().to_string();
        let simbolo = dto.simbolo.trim().to_string();

        if nombre.is_empty() {
            return Err(validacion("nombre", "Escribe el nombre de la moneda"));
        }

        if simbolo.is_empty() {
            return Err(validacion("simbolo", "Escribe el símbolo de la moneda"));
        }

        if catalogo(self.repo)?
            .iter()
            .any(|moneda| moneda.codigo == dto.codigo)
        {
            return Err(validacion("codigo", "El código ya existe"));
        }

        self.repo
            .guardar_evento(&EventoLibro::MonedaCreada(MonedaCreada {
                id: self.generador_id.nuevo_id(),
                codigo: dto.codigo.clone(),
                nombre: nombre.clone(),
                simbolo: simbolo.clone(),
                decimales: dto.decimales,
                timestamp: self.reloj.ahora(),
                dispositivo_origen: self.dispositivo.clone(),
            }))?;

        dominio::moneda::registrar_moneda_personalizada(&dto.codigo, &simbolo, dto.decimales);

        Ok(MonedaDto {
            codigo: dto.codigo,
            nombre,
            simbolo,
            decimales: dto.decimales,
            es_de_fabrica: false,
        })
    }
}
