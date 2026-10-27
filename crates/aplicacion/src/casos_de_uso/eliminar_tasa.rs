use dominio::{EventoLibro, TasaEliminada};

use crate::{
    dtos::EliminarTasaDto,
    errores::validacion,
    puertos::{GeneradorId, Reloj, RepositorioLibro},
    ErrorAplicacion,
};

pub struct EliminarTasaUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> EliminarTasaUseCase<'a, R, C, G> {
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

    pub fn ejecutar(&mut self, dto: EliminarTasaDto) -> Result<(), ErrorAplicacion> {
        let id = uuid::Uuid::parse_str(&dto.tasa_id)
            .map_err(|_| validacion("tasa_id", "El identificador de tasa no es válido"))?;

        if self.repo.obtener_tasa_por_id(&id.to_string())?.is_none() {
            return Err(validacion("tasa_id", "La tasa no existe o ya fue anulada"));
        }

        self.repo
            .guardar_evento(&EventoLibro::TasaEliminada(TasaEliminada {
                id: self.generador_id.nuevo_id(),
                tasa_id: id,
                timestamp: self.reloj.ahora(),
                dispositivo_origen: self.dispositivo.clone(),
            }))
    }
}
