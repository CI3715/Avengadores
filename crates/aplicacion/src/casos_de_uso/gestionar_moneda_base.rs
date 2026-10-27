use dominio::{EventoLibro, MonedaBaseCambiada};

use crate::{
    dtos::CambiarMonedaBaseDto,
    errores::validacion,
    puertos::{GeneradorId, Reloj, RepositorioLibro},
    soporte_entrega4::catalogo,
    ErrorAplicacion,
};

pub struct GestionarMonedaBaseUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> GestionarMonedaBaseUseCase<'a, R, C, G> {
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

    pub fn obtener(&self) -> Result<String, ErrorAplicacion> {
        self.repo.obtener_moneda_base()
    }

    pub fn cambiar(&mut self, dto: CambiarMonedaBaseDto) -> Result<(), ErrorAplicacion> {
        if !catalogo(self.repo)?
            .iter()
            .any(|moneda| moneda.codigo == dto.nueva_moneda_base)
        {
            return Err(validacion(
                "nueva_moneda_base",
                "La moneda base no pertenece al catálogo",
            ));
        }

        self.repo
            .guardar_evento(&EventoLibro::MonedaBaseCambiada(MonedaBaseCambiada {
                id: self.generador_id.nuevo_id(),
                nueva_moneda_base: dto.nueva_moneda_base,
                timestamp: self.reloj.ahora(),
                dispositivo_origen: self.dispositivo.clone(),
            }))
    }
}
