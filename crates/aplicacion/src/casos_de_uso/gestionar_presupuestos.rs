use dominio::{
    presupuesto::{
        validar_anio_mes, validar_parametros_presupuesto, UMBRAL_PORCENTAJE_POR_DEFECTO,
    },
    EventoLibro, Monto, PresupuestoDefinido, PresupuestoQuitado,
};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::{
    errores::ErrorAplicacion,
    proyeccion_e9::{proyectar_categorias, proyectar_presupuesto_vigente, PresupuestoVigente},
    puertos::{GeneradorId, Reloj, RepositorioLibro},
    soporte_entrega4::catalogo,
};

use super::gestionar_categorias::{buscar_categoria, error_categoria};

#[derive(Debug, Deserialize)]
pub struct DefinirPresupuestoDto {
    pub categoria_id: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub monto_limite: Decimal,
    #[serde(default)]
    pub umbral_porcentaje: Option<u8>,
    #[serde(default)]
    pub anio_mes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct QuitarPresupuestoDto {
    pub categoria_id: String,
    #[serde(default)]
    pub anio_mes: Option<String>,
}

pub struct DefinirPresupuestoUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> DefinirPresupuestoUseCase<'a, R, C, G> {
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

    pub fn ejecutar(
        &mut self,
        dto: DefinirPresupuestoDto,
    ) -> Result<PresupuestoVigente, ErrorAplicacion> {
        let ahora = self.reloj.ahora();
        let fecha_contable = self.reloj.fecha_contable();
        let anio_mes = dto
            .anio_mes
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| fecha_contable.format("%Y-%m").to_string());
        validar_mes_presupuesto(&anio_mes)?;

        let eventos = self.repo.listar_eventos()?;
        let categorias = proyectar_categorias(&eventos);
        let categoria = buscar_categoria(&categorias, dto.categoria_id.trim())?;

        if categoria.archivada {
            return Err(error_categoria(
                "categoria_id",
                "No se puede definir un presupuesto en una categoría archivada.",
            ));
        }

        let umbral = dto
            .umbral_porcentaje
            .unwrap_or(UMBRAL_PORCENTAJE_POR_DEFECTO);
        validar_parametros_presupuesto(dto.monto_limite, umbral, categoria.tipo)?;

        let moneda_base = self.repo.obtener_moneda_base()?;
        let monedas = catalogo(self.repo)?;
        let moneda = monedas
            .iter()
            .find(|moneda| moneda.codigo == moneda_base)
            .ok_or_else(|| {
                error_categoria("moneda", "La moneda base no pertenece al catálogo activo.")
            })?;

        Monto::validar_escala(dto.monto_limite, moneda.decimales, &moneda_base)?;

        self.repo
            .guardar_evento(&EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
                id: self.generador_id.nuevo_id(),
                categoria_id: categoria.id.clone(),
                monto_limite: dto.monto_limite,
                moneda: moneda_base.clone(),
                umbral_porcentaje: umbral,
                anio_mes: anio_mes.clone(),
                timestamp: ahora,
                dispositivo_origen: self.dispositivo.clone(),
            }))?;

        Ok(PresupuestoVigente {
            categoria_id: categoria.id.clone(),
            monto_limite: dto.monto_limite,
            moneda: moneda_base,
            umbral_porcentaje: umbral,
            anio_mes_inicio: anio_mes,
        })
    }
}

pub struct QuitarPresupuestoUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> QuitarPresupuestoUseCase<'a, R, C, G> {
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

    pub fn ejecutar(&mut self, dto: QuitarPresupuestoDto) -> Result<(), ErrorAplicacion> {
        let ahora = self.reloj.ahora();
        let fecha_contable = self.reloj.fecha_contable();
        let anio_mes = dto
            .anio_mes
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| fecha_contable.format("%Y-%m").to_string());
        validar_mes_presupuesto(&anio_mes)?;

        let eventos = self.repo.listar_eventos()?;
        let categorias = proyectar_categorias(&eventos);
        let categoria = buscar_categoria(&categorias, dto.categoria_id.trim())?;

        if proyectar_presupuesto_vigente(&eventos, &categoria.id, &anio_mes).is_none() {
            return Ok(());
        }

        self.repo
            .guardar_evento(&EventoLibro::PresupuestoQuitado(PresupuestoQuitado {
                id: self.generador_id.nuevo_id(),
                categoria_id: categoria.id.clone(),
                anio_mes,
                timestamp: ahora,
                dispositivo_origen: self.dispositivo.clone(),
            }))
    }
}

pub(crate) fn validar_mes_presupuesto(anio_mes: &str) -> Result<(), ErrorAplicacion> {
    let bytes = anio_mes.as_bytes();
    if bytes.len() != 7
        || bytes[4] != b'-'
        || !bytes[..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..].iter().all(u8::is_ascii_digit)
    {
        return Err(error_categoria(
            "anio_mes",
            "El mes debe tener formato YYYY-MM.",
        ));
    }

    validar_anio_mes(anio_mes)?;
    Ok(())
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PresupuestoMesDto {
    pub categoria_id: String,
    pub nombre_categoria: String,
    pub padre_id: Option<String>,
    pub archivada: bool,
    pub anio_mes: String,
    pub moneda: String,
    pub monto_limite: Decimal,
    pub umbral_porcentaje: u8,
    pub gastado: Option<Decimal>,
    pub porcentaje: Option<u32>,
    pub estado: Option<crate::soporte_presupuestos_pi::EstadoPresupuesto>,
    pub tasas_faltantes: Vec<String>,
}

pub struct ConsultarPresupuestosMesUseCase<'a, R: RepositorioLibro> {
    pub repo: &'a R,
    reloj: Option<&'a dyn Reloj>,
}

impl<'a, R: RepositorioLibro> ConsultarPresupuestosMesUseCase<'a, R> {
    pub fn nuevo(repo: &'a R) -> Self {
        Self { repo, reloj: None }
    }

    pub fn con_reloj(mut self, reloj: &'a dyn Reloj) -> Self {
        self.reloj = Some(reloj);
        self
    }

    pub fn ejecutar(
        &self,
        anio_mes: Option<&str>,
    ) -> Result<Vec<PresupuestoMesDto>, ErrorAplicacion> {
        let mes = match anio_mes {
            Some(mes) => mes.to_string(),
            None => self
                .reloj
                .ok_or_else(|| error_categoria("anio_mes", "Indica el mes o configura el reloj."))?
                .fecha_contable()
                .format("%Y-%m")
                .to_string(),
        };

        let eventos = self.repo.listar_eventos()?;
        let tasas = self.repo.listar_tasas_activas()?;
        consultar_presupuestos_con_eventos(&eventos, &tasas, &mes)
    }
}

pub(crate) fn consultar_presupuestos_con_eventos(
    eventos: &[EventoLibro],
    tasas: &[dominio::TasaRegistrada],
    anio_mes: &str,
) -> Result<Vec<PresupuestoMesDto>, ErrorAplicacion> {
    use crate::{
        gastos_e9::{proyectar_gastos, valorar_gasto},
        proyeccion_e9::proyectar_presupuestos_mes,
        soporte_presupuestos_pi::{calcular_porcentaje_redondeado, clasificar_estado_presupuesto},
    };

    let (desde, hasta) = rango_mes_presupuesto(anio_mes)?;
    let categorias = proyectar_categorias(eventos);
    let gastos = proyectar_gastos(eventos)?;
    let presupuestos = proyectar_presupuestos_mes(eventos, anio_mes);
    let mut resultado = Vec::new();

    for presupuesto in presupuestos {
        let categoria = buscar_categoria(&categorias, &presupuesto.categoria_id)?;
        let mut gastado = Decimal::ZERO;
        let mut faltantes = std::collections::BTreeSet::new();

        for gasto in &gastos {
            if gasto.fecha < desde || gasto.fecha > hasta {
                continue;
            }

            let pertenece = gasto.categoria_id == categoria.id
                || categorias.iter().any(|hija| {
                    hija.id == gasto.categoria_id
                        && hija.padre_id.as_deref() == Some(categoria.id.as_str())
                });

            if !pertenece {
                continue;
            }

            match valorar_gasto(gasto, &presupuesto.moneda, tasas) {
                Ok(valor) => {
                    gastado = gastado.checked_add(valor).ok_or_else(|| {
                        error_categoria("monto", "El gasto acumulado excede el rango decimal.")
                    })?;
                }
                Err(ErrorAplicacion::Dominio(
                    error @ dominio::ErrorDominio::TasaFaltante { .. },
                )) => {
                    faltantes.insert(error.to_string());
                }
                Err(error) => return Err(error),
            }
        }

        let (total, porcentaje, estado) = if faltantes.is_empty() {
            let estado = clasificar_estado_presupuesto(
                gastado,
                presupuesto.monto_limite,
                presupuesto.umbral_porcentaje,
            )
            .map_err(|mensaje| error_categoria("presupuesto", &mensaje))?;

            (
                Some(gastado),
                Some(calcular_porcentaje_redondeado(
                    gastado,
                    presupuesto.monto_limite,
                )),
                Some(estado),
            )
        } else {
            (None, None, None)
        };

        resultado.push(PresupuestoMesDto {
            categoria_id: categoria.id.clone(),
            nombre_categoria: categoria.nombre.clone(),
            padre_id: categoria.padre_id.clone(),
            archivada: categoria.archivada,
            anio_mes: anio_mes.to_string(),
            moneda: presupuesto.moneda,
            monto_limite: presupuesto.monto_limite,
            umbral_porcentaje: presupuesto.umbral_porcentaje,
            gastado: total,
            porcentaje,
            estado,
            tasas_faltantes: faltantes.into_iter().collect(),
        });
    }

    Ok(resultado)
}

pub(crate) fn rango_mes_presupuesto(
    anio_mes: &str,
) -> Result<(chrono::NaiveDate, chrono::NaiveDate), ErrorAplicacion> {
    validar_mes_presupuesto(anio_mes)?;

    let desde = chrono::NaiveDate::parse_from_str(&format!("{anio_mes}-01"), "%Y-%m-%d")
        .map_err(|_| error_categoria("anio_mes", "El mes no es válido."))?;

    let hasta = desde
        .checked_add_months(chrono::Months::new(1))
        .and_then(|siguiente| siguiente.pred_opt())
        .ok_or_else(|| error_categoria("anio_mes", "El mes excede el rango permitido."))?;

    Ok((desde, hasta))
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AvisoPresupuestoDto {
    pub categoria_id: String,
    pub nombre_categoria: String,
    pub anio_mes: String,
    pub moneda: String,
    pub aviso: crate::soporte_presupuestos_pi::AvisoPresupuesto,
}

/// Calcula avisos informativos. Cualquier fallo se convierte en advertencia
/// para que el registro del gasto pueda terminar correctamente.
pub(crate) fn avisos_del_movimiento<R: RepositorioLibro>(
    repo: &R,
    eventos_antes: &[EventoLibro],
    movimiento: &dominio::MovimientoRegistrado,
) -> (Vec<AvisoPresupuestoDto>, Option<String>) {
    use crate::soporte_presupuestos_pi::detectar_cruce_presupuesto;

    if movimiento.tipo != dominio::TipoMovimiento::Gasto {
        return (Vec::new(), None);
    }

    let calcular = || -> Result<(Vec<AvisoPresupuestoDto>, Option<String>), ErrorAplicacion> {
        let mes = movimiento.fecha.format("%Y-%m").to_string();
        let tasas = repo.listar_tasas_activas()?;
        let antes = consultar_presupuestos_con_eventos(eventos_antes, &tasas, &mes)?;

        let mut eventos_despues = eventos_antes.to_vec();
        eventos_despues.push(EventoLibro::MovimientoRegistrado(movimiento.clone()));

        let despues = consultar_presupuestos_con_eventos(&eventos_despues, &tasas, &mes)?;

        let mut avisos = Vec::new();
        let mut advertencias = std::collections::BTreeSet::new();

        for presupuesto in &despues {
            advertencias.extend(presupuesto.tasas_faltantes.iter().cloned());

            let anterior = antes
                .iter()
                .find(|anterior| anterior.categoria_id == presupuesto.categoria_id);

            let estados = anterior
                .and_then(|anterior| anterior.estado.as_ref())
                .zip(presupuesto.estado.as_ref());

            if let Some((estado_antes, estado_despues)) = estados {
                if let Some(aviso) = detectar_cruce_presupuesto(estado_antes, estado_despues) {
                    avisos.push(AvisoPresupuestoDto {
                        categoria_id: presupuesto.categoria_id.clone(),
                        nombre_categoria: presupuesto.nombre_categoria.clone(),
                        anio_mes: mes.clone(),
                        moneda: presupuesto.moneda.clone(),
                        aviso,
                    });
                }
            }
        }

        let advertencia = if advertencias.is_empty() {
            None
        } else {
            Some(advertencias.into_iter().collect::<Vec<_>>().join(". "))
        };

        Ok((avisos, advertencia))
    };

    match calcular() {
        Ok(resultado) => resultado,
        Err(_) => (
            Vec::new(),
            Some(
                "El movimiento se guardó, pero no se pudo calcular el avance del presupuesto."
                    .to_string(),
            ),
        ),
    }
}
