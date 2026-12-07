use chrono::{Datelike, NaiveDate};
use uuid::Uuid;

use crate::{
    dtos::{ConsultaInformeRangoDto, EvolucionMensualDto, EvolucionPatrimonioDto, MonedaDto},
    errores::{validacion, ErrorAplicacion},
    proyeccion_e10::{proyectar_evolucion_mensual, proyectar_patrimonio_mensual},
    puertos::{Reloj, RepositorioLibro},
    soporte_entrega4::catalogo,
};

fn retroceder_once_meses_inicio(fecha: NaiveDate) -> NaiveDate {
    let total_meses = fecha.year() * 12 + (fecha.month() as i32 - 1) - 11;
    let anio = total_meses.div_euclid(12);
    let mes = (total_meses.rem_euclid(12) + 1) as u32;
    NaiveDate::from_ymd_opt(anio, mes, 1).expect("fecha inicio de ventana de 12 meses válida")
}

fn resolver_rango(
    dto: &ConsultaInformeRangoDto,
    hoy: NaiveDate,
) -> Result<(NaiveDate, NaiveDate, Option<Uuid>), ErrorAplicacion> {
    let hasta = dto.hasta.unwrap_or(hoy);
    let desde = dto
        .desde
        .unwrap_or_else(|| retroceder_once_meses_inicio(hasta));

    if desde > hasta {
        return Err(validacion(
            "desde",
            "La fecha inicial debe ser anterior o igual a la final.",
        ));
    }

    let cuenta_id = dto
        .cuenta_id
        .as_deref()
        .map(|raw| {
            Uuid::parse_str(raw.trim())
                .map_err(|_| validacion("cuenta_id", "El identificador de cuenta no es válido."))
        })
        .transpose()?;

    Ok((desde, hasta, cuenta_id))
}

fn obtener_moneda_base_dto<R: RepositorioLibro>(repo: &R) -> Result<MonedaDto, ErrorAplicacion> {
    let monedas = catalogo(repo)?;
    let codigo_base = repo.obtener_moneda_base()?;
    monedas
        .into_iter()
        .find(|m| m.codigo == codigo_base)
        .ok_or_else(|| validacion("moneda_base", "La moneda base no pertenece al catálogo."))
}

pub struct ConsultarEvolucionPatrimonioUseCase<'a, R: RepositorioLibro, C: Reloj> {
    pub repo: &'a R,
    pub reloj: &'a C,
}

impl<'a, R: RepositorioLibro, C: Reloj> ConsultarEvolucionPatrimonioUseCase<'a, R, C> {
    pub fn nuevo(repo: &'a R, reloj: &'a C) -> Self {
        Self { repo, reloj }
    }

    pub fn ejecutar(
        &self,
        dto: ConsultaInformeRangoDto,
    ) -> Result<EvolucionPatrimonioDto, ErrorAplicacion> {
        let hoy = self.reloj.ahora().date_naive();
        let (desde, hasta, cuenta_filtro) = resolver_rango(&dto, hoy)?;
        let eventos = self.repo.listar_eventos()?;
        let tasas = self.repo.listar_tasas_activas()?;
        let moneda_base = obtener_moneda_base_dto(self.repo)?;

        let (puntos, hay_datos) = proyectar_patrimonio_mensual(
            &eventos,
            &tasas,
            &moneda_base,
            desde,
            hasta,
            cuenta_filtro,
        )?;

        Ok(EvolucionPatrimonioDto {
            desde,
            hasta,
            cuenta_id: cuenta_filtro.map(|id| id.to_string()),
            moneda_base: moneda_base.codigo,
            hay_datos,
            puntos,
        })
    }
}

pub struct ConsultarEvolucionMensualUseCase<'a, R: RepositorioLibro, C: Reloj> {
    pub repo: &'a R,
    pub reloj: &'a C,
}

impl<'a, R: RepositorioLibro, C: Reloj> ConsultarEvolucionMensualUseCase<'a, R, C> {
    pub fn nuevo(repo: &'a R, reloj: &'a C) -> Self {
        Self { repo, reloj }
    }

    pub fn ejecutar(
        &self,
        dto: ConsultaInformeRangoDto,
    ) -> Result<EvolucionMensualDto, ErrorAplicacion> {
        let hoy = self.reloj.ahora().date_naive();
        let (desde, hasta, cuenta_filtro) = resolver_rango(&dto, hoy)?;
        let eventos = self.repo.listar_eventos()?;
        let tasas = self.repo.listar_tasas_activas()?;
        let moneda_base = obtener_moneda_base_dto(self.repo)?;

        let (meses, hay_datos) = proyectar_evolucion_mensual(
            &eventos,
            &tasas,
            &moneda_base,
            desde,
            hasta,
            cuenta_filtro,
        )?;

        Ok(EvolucionMensualDto {
            desde,
            hasta,
            cuenta_id: cuenta_filtro.map(|id| id.to_string()),
            moneda_base: moneda_base.codigo,
            hay_datos,
            meses,
        })
    }
}
