use std::collections::{BTreeMap, BTreeSet};

use chrono::{Datelike, NaiveDate};
use dominio::{EventoLibro, TipoCategoria};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    errores::{validacion, ErrorAplicacion},
    gastos_e9::{proyectar_gastos, valorar_gasto},
    proyeccion_e9::proyectar_categorias,
    puertos::{Reloj, RepositorioLibro},
};

use super::gestionar_presupuestos::{
    consultar_presupuestos_con_eventos, rango_mes_presupuesto, PresupuestoMesDto,
};

#[derive(Debug, Default, Deserialize)]
pub struct ConsultaGastoPorCategoriaDto {
    #[serde(default)]
    pub desde: Option<NaiveDate>,
    #[serde(default)]
    pub hasta: Option<NaiveDate>,
    #[serde(default)]
    pub cuenta_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GastoCategoriaDto {
    pub categoria_id: String,
    pub nombre: String,
    pub padre_id: Option<String>,
    pub archivada: bool,
    pub gasto_directo: Option<Decimal>,
    pub gasto_con_subcategorias: Option<Decimal>,
    pub tasas_faltantes: Vec<String>,
    /// Presupuesto global del mes, independiente del filtro de cuenta.
    pub presupuesto: Option<PresupuestoMesDto>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InformeGastoPorCategoriaDto {
    pub desde: NaiveDate,
    pub hasta: NaiveDate,
    pub cuenta_id: Option<String>,
    pub moneda: String,
    pub total_gastos: Option<Decimal>,
    pub tasas_faltantes: Vec<String>,
    pub categorias: Vec<GastoCategoriaDto>,
}

#[derive(Default, Clone)]
struct Acumulado {
    monto: Decimal,
    cantidad: usize,
    faltantes: BTreeSet<String>,
}

impl Acumulado {
    fn total(&self) -> Option<Decimal> {
        self.faltantes.is_empty().then_some(self.monto)
    }

    fn incorporar(&mut self, otro: &Self) -> Result<(), ErrorAplicacion> {
        self.monto = self
            .monto
            .checked_add(otro.monto)
            .ok_or_else(|| validacion("monto", "El total excede el rango decimal."))?;
        self.cantidad += otro.cantidad;
        self.faltantes.extend(otro.faltantes.iter().cloned());
        Ok(())
    }
}

pub struct ConsultarGastoPorCategoriaUseCase<'a, R: RepositorioLibro, C: Reloj> {
    pub repo: &'a R,
    pub reloj: &'a C,
}

impl<'a, R: RepositorioLibro, C: Reloj> ConsultarGastoPorCategoriaUseCase<'a, R, C> {
    pub fn nuevo(repo: &'a R, reloj: &'a C) -> Self {
        Self { repo, reloj }
    }

    pub fn ejecutar(
        &self,
        dto: ConsultaGastoPorCategoriaDto,
    ) -> Result<InformeGastoPorCategoriaDto, ErrorAplicacion> {
        let mes_actual = self.reloj.fecha_contable().format("%Y-%m").to_string();
        let (inicio_actual, fin_actual) = rango_mes_presupuesto(&mes_actual)?;
        let desde = dto.desde.unwrap_or(inicio_actual);
        let hasta = dto.hasta.unwrap_or(fin_actual);

        if desde > hasta {
            return Err(validacion(
                "desde",
                "La fecha inicial debe ser anterior o igual a la final.",
            ));
        }

        let eventos = self.repo.listar_eventos()?;
        let cuenta_filtro = dto
            .cuenta_id
            .as_deref()
            .map(|id| {
                Uuid::parse_str(id.trim()).map_err(|_| {
                    validacion("cuenta_id", "El identificador de cuenta no es válido.")
                })
            })
            .transpose()?;

        if let Some(id) = cuenta_filtro {
            let existe = eventos.iter().any(|evento| {
                matches!(evento, EventoLibro::CuentaCreada(cuenta) if cuenta.cuenta_id == id)
            });
            if !existe {
                return Err(validacion("cuenta_id", "La cuenta indicada no existe."));
            }
        }

        let moneda = self.repo.obtener_moneda_base()?;
        let tasas = self.repo.listar_tasas_activas()?;
        let categorias = proyectar_categorias(&eventos);
        let gastos = proyectar_gastos(&eventos)?;
        let mut directos: BTreeMap<String, Acumulado> = BTreeMap::new();

        for gasto in gastos {
            if gasto.fecha < desde
                || gasto.fecha > hasta
                || cuenta_filtro.is_some_and(|id| id != gasto.cuenta_id)
            {
                continue;
            }

            let categoria = categorias
                .iter()
                .find(|categoria| categoria.id == gasto.categoria_id)
                .ok_or_else(|| {
                    validacion(
                        "categoria_id",
                        "Un gasto hace referencia a una categoría inexistente.",
                    )
                })?;

            if categoria.tipo != TipoCategoria::Gasto {
                return Err(validacion(
                    "categoria_id",
                    "Un gasto tiene asignada una categoría de ingreso.",
                ));
            }

            let acumulado = directos.entry(gasto.categoria_id.clone()).or_default();
            acumulado.cantidad += 1;

            match valorar_gasto(&gasto, &moneda, &tasas) {
                Ok(valor) => {
                    acumulado.monto = acumulado
                        .monto
                        .checked_add(valor)
                        .ok_or_else(|| validacion("monto", "El total excede el rango decimal."))?;
                }
                Err(ErrorAplicacion::Dominio(
                    error @ dominio::ErrorDominio::TasaFaltante { .. },
                )) => {
                    acumulado.faltantes.insert(error.to_string());
                }
                Err(error) => return Err(error),
            }
        }

        // Cada gasto cuenta una sola vez en el total general.
        let mut total = Acumulado::default();
        for acumulado in directos.values() {
            total.incorporar(acumulado)?;
        }

        let mismo_mes = desde.year() == hasta.year() && desde.month() == hasta.month();
        let presupuestos = if mismo_mes {
            consultar_presupuestos_con_eventos(
                &eventos,
                &tasas,
                &desde.format("%Y-%m").to_string(),
            )?
        } else {
            Vec::new()
        };

        let mut filas = Vec::new();
        for categoria in categorias
            .iter()
            .filter(|categoria| categoria.tipo == TipoCategoria::Gasto)
        {
            let directo = directos.get(&categoria.id).cloned().unwrap_or_default();
            let mut con_hijas = directo.clone();

            for hija in categorias
                .iter()
                .filter(|hija| hija.padre_id.as_deref() == Some(categoria.id.as_str()))
            {
                if let Some(acumulado) = directos.get(&hija.id) {
                    con_hijas.incorporar(acumulado)?;
                }
            }

            if categoria.archivada && con_hijas.cantidad == 0 {
                continue;
            }

            filas.push(GastoCategoriaDto {
                categoria_id: categoria.id.clone(),
                nombre: categoria.nombre.clone(),
                padre_id: categoria.padre_id.clone(),
                archivada: categoria.archivada,
                gasto_directo: directo.total(),
                gasto_con_subcategorias: con_hijas.total(),
                tasas_faltantes: con_hijas.faltantes.into_iter().collect(),
                presupuesto: presupuestos
                    .iter()
                    .find(|presupuesto| presupuesto.categoria_id == categoria.id)
                    .cloned(),
            });
        }

        filas.sort_by(|a, b| {
            a.padre_id
                .cmp(&b.padre_id)
                .then(a.nombre.to_lowercase().cmp(&b.nombre.to_lowercase()))
                .then(a.categoria_id.cmp(&b.categoria_id))
        });

        Ok(InformeGastoPorCategoriaDto {
            desde,
            hasta,
            cuenta_id: cuenta_filtro.map(|id| id.to_string()),
            moneda,
            total_gastos: total.total(),
            tasas_faltantes: total.faltantes.into_iter().collect(),
            categorias: filas,
        })
    }
}
