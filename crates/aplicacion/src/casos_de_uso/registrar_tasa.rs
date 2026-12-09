use dominio::{EventoLibro, TasaRegistrada};
use rust_decimal::Decimal;

use crate::{
    dtos::{RegistrarTasaDto, TasaDto},
    errores::validacion,
    puertos::{GeneradorId, Reloj, RepositorioLibro},
    soporte_entrega4::catalogo,
    ErrorAplicacion,
};

pub(crate) fn tasa_dto(tasa: TasaRegistrada) -> TasaDto {
    TasaDto {
        id: tasa.id.to_string(),
        moneda_origen: tasa.moneda_origen,
        moneda_destino: tasa.moneda_destino,
        valor: tasa.valor,
        fecha: tasa.fecha,
        fuente: tasa.fuente,
        fecha_registro: tasa.timestamp.to_rfc3339(),
    }
}

pub struct RegistrarTasaUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> RegistrarTasaUseCase<'a, R, C, G> {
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

    pub fn ejecutar(&mut self, dto: RegistrarTasaDto) -> Result<TasaDto, ErrorAplicacion> {
        let monedas = catalogo(self.repo)?;

        for codigo in [&dto.moneda_origen, &dto.moneda_destino] {
            if !monedas.iter().any(|m| m.codigo == *codigo) {
                return Err(validacion(
                    "moneda",
                    format!("La moneda {} no existe en el catálogo", codigo),
                ));
            }
        }

        let ahora = self.reloj.ahora();

        let tasa = TasaRegistrada {
            id: self.generador_id.nuevo_id(),
            moneda_origen: dto.moneda_origen,
            moneda_destino: dto.moneda_destino,
            valor: dto.valor,
            fecha: dto.fecha,
            fuente: dto.fuente.trim().into(),
            timestamp: ahora,
            dispositivo_origen: self.dispositivo.clone(),
        };

        // Controles de entrada con los tipos actualmente disponibles.
        // La delegación al constructor de dominio se coordina con Alejandro.
        if tasa.moneda_origen == tasa.moneda_destino {
            return Err(validacion(
                "moneda_destino",
                "El par debe usar monedas distintas",
            ));
        }

        if tasa.valor <= Decimal::ZERO {
            return Err(validacion("valor", "La tasa debe ser mayor que cero"));
        }

        if tasa.valor.scale() > 8 {
            return Err(validacion(
                "valor",
                "El valor de la tasa no puede tener más de 8 decimales",
            ));
        }

        if tasa.fecha > self.reloj.fecha_contable() {
            return Err(validacion(
                "fecha",
                "La fecha de la tasa no puede ser futura",
            ));
        }

        if tasa.fuente.is_empty() {
            return Err(validacion("fuente", "Indica la fuente de la tasa"));
        }

        self.repo
            .guardar_evento(&EventoLibro::TasaRegistrada(tasa.clone()))?;

        Ok(tasa_dto(tasa))
    }
}
