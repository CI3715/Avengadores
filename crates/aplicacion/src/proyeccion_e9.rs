use std::collections::{BTreeMap, HashMap, HashSet};

use dominio::{
    catalogo_categorias_base, normalizar_texto, ordenar_eventos_canonicamente, Categoria,
    EventoLibro, TipoCategoria,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Proyección pura de una categoría o subcategoría tras reproducir el historial de eventos (RF-LIB-07).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoriaProyectada {
    pub id: String,
    pub nombre: String,
    pub tipo: TipoCategoria,
    pub padre_id: Option<String>,
    pub es_personalizada: bool,
    pub archivada: bool,
    pub tiene_nombre_duplicado: bool,
    pub tiene_movimientos_o_presupuesto: bool,
}

impl CategoriaProyectada {
    /// Convierte la proyección en la entidad de dominio `Categoria`.
    pub fn a_categoria(&self) -> Categoria {
        Categoria {
            id: self.id.clone(),
            nombre: self.nombre.clone(),
            es_personalizada: self.es_personalizada,
            tipo: self.tipo,
            padre_id: self.padre_id.clone(),
            archivada: self.archivada,
        }
    }
}

/// Proyección pura del presupuesto vigente de una categoría o subcategoría para un mes dado (RF-PRE-01).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresupuestoVigente {
    pub categoria_id: String,
    pub monto_limite: Decimal,
    pub moneda: String,
    pub umbral_porcentaje: u8,
    pub anio_mes_inicio: String,
}

/// Proyecta el catálogo completo de categorías y subcategorías a partir de un slice de eventos.
///
/// Ordena los eventos canónicamente (`ordenar_eventos_canonicamente`) para garantizar
/// determinismo sin importar el orden de llegada o sincronización.
pub fn proyectar_categorias(eventos: &[EventoLibro]) -> Vec<CategoriaProyectada> {
    let mut ordenados = eventos.to_vec();
    ordenar_eventos_canonicamente(&mut ordenados);

    let mut categorias: Vec<CategoriaProyectada> = catalogo_categorias_base()
        .into_iter()
        .map(|c| CategoriaProyectada {
            id: c.id,
            nombre: c.nombre,
            tipo: c.tipo,
            padre_id: c.padre_id,
            es_personalizada: c.es_personalizada,
            archivada: c.archivada,
            tiene_nombre_duplicado: false,
            tiene_movimientos_o_presupuesto: false,
        })
        .collect();

    let mut categorias_con_uso: HashSet<String> = HashSet::new();
    let mut eventos_vistos: HashSet<uuid::Uuid> = HashSet::new();

    for evento in &ordenados {
        if !eventos_vistos.insert(evento.id()) {
            continue;
        }
        match evento {
            EventoLibro::CategoriaCreada(e) => {
                let padre_archivado = e
                    .padre_id
                    .as_deref()
                    .is_some_and(|pid| categorias.iter().any(|c| c.id == pid && c.archivada));
                categorias.push(CategoriaProyectada {
                    id: e.id.to_string(),
                    nombre: e.nombre.clone(),
                    tipo: e.tipo,
                    padre_id: e.padre_id.clone(),
                    es_personalizada: true,
                    archivada: padre_archivado,
                    tiene_nombre_duplicado: false,
                    tiene_movimientos_o_presupuesto: false,
                });
            }
            EventoLibro::CategoriaRenombrada(e) => {
                if let Some(cat) = categorias.iter_mut().find(|c| c.id == e.categoria_id) {
                    cat.nombre = e.nuevo_nombre.clone();
                }
            }
            EventoLibro::CategoriaArchivada(e) => {
                for cat in &mut categorias {
                    if cat.id == e.categoria_id
                        || cat.padre_id.as_deref() == Some(e.categoria_id.as_str())
                    {
                        cat.archivada = true;
                    }
                }
            }
            EventoLibro::CategoriaEliminada(e) => {
                let tiene_hijas = categorias
                    .iter()
                    .any(|c| c.padre_id.as_deref() == Some(e.categoria_id.as_str()));
                if categorias_con_uso.contains(&e.categoria_id) || tiene_hijas {
                    for cat in &mut categorias {
                        if cat.id == e.categoria_id {
                            cat.archivada = true;
                        }
                    }
                } else {
                    categorias.retain(|c| c.id != e.categoria_id);
                }
            }
            EventoLibro::MovimientoRegistrado(e) => {
                categorias_con_uso.insert(e.categoria_id.clone());
            }
            EventoLibro::MovimientoCorregido(e) => {
                if let Some(cat_id) = &e.nueva_categoria_id {
                    categorias_con_uso.insert(cat_id.clone());
                }
            }
            EventoLibro::GastoDeGrupoAplicado(e) => {
                categorias_con_uso.insert(e.categoria_efectiva().to_string());
            }
            EventoLibro::PresupuestoDefinido(e) => {
                categorias_con_uso.insert(e.categoria_id.clone());
            }
            EventoLibro::PresupuestoQuitado(e) => {
                categorias_con_uso.insert(e.categoria_id.clone());
            }
            EventoLibro::CuentaCreada(_)
            | EventoLibro::TasaRegistrada(_)
            | EventoLibro::TasaEliminada(_)
            | EventoLibro::MonedaCreada(_)
            | EventoLibro::MonedaBaseCambiada(_) => {}
        }
    }

    // Marcar categorías que tienen movimientos o presupuestos asociados
    for cat in &mut categorias {
        cat.tiene_movimientos_o_presupuesto = categorias_con_uso.contains(&cat.id);
    }

    // Detectar hermanas activas (no archivadas) con el mismo padre_id y nombre normalizado
    let mut conteos_hermanas: HashMap<(Option<String>, String), usize> = HashMap::new();
    for cat in &categorias {
        if !cat.archivada {
            let clave = (cat.padre_id.clone(), normalizar_texto(&cat.nombre));
            *conteos_hermanas.entry(clave).or_insert(0) += 1;
        }
    }

    for cat in &mut categorias {
        if !cat.archivada {
            let clave = (cat.padre_id.clone(), normalizar_texto(&cat.nombre));
            cat.tiene_nombre_duplicado = conteos_hermanas.get(&clave).copied().unwrap_or(0) > 1;
        }
    }

    categorias
}

/// Proyecta el presupuesto vigente de una categoría para un mes específico (`YYYY-MM`).
///
/// Un presupuesto rige desde su `anio_mes` en adelante hasta que se cambie o se quite.
/// Los cambios en un mes afectan a ese mes y los siguientes, preservando el límite
/// histórico de los meses anteriores (Sección 2.2.1).
pub fn proyectar_presupuesto_vigente(
    eventos: &[EventoLibro],
    categoria_id: &str,
    anio_mes: &str,
) -> Option<PresupuestoVigente> {
    let mut ordenados = eventos.to_vec();
    ordenar_eventos_canonicamente(&mut ordenados);

    let mut vistos = HashSet::new();
    let mut eventos_presupuesto: Vec<(&str, usize, &EventoLibro)> = Vec::new();
    for (idx, evento) in ordenados.iter().enumerate() {
        if !vistos.insert(evento.id()) {
            continue;
        }
        match evento {
            EventoLibro::PresupuestoDefinido(e)
                if e.categoria_id == categoria_id && e.anio_mes.as_str() <= anio_mes =>
            {
                eventos_presupuesto.push((e.anio_mes.as_str(), idx, evento));
            }
            EventoLibro::PresupuestoQuitado(e)
                if e.categoria_id == categoria_id && e.anio_mes.as_str() <= anio_mes =>
            {
                eventos_presupuesto.push((e.anio_mes.as_str(), idx, evento));
            }
            _ => {}
        }
    }
    eventos_presupuesto.sort_by(|a, b| a.0.cmp(b.0).then_with(|| a.1.cmp(&b.1)));

    let mut vigente: Option<PresupuestoVigente> = None;
    for (_, _, evento) in eventos_presupuesto {
        match evento {
            EventoLibro::PresupuestoDefinido(e) => {
                vigente = Some(PresupuestoVigente {
                    categoria_id: e.categoria_id.clone(),
                    monto_limite: e.monto_limite,
                    moneda: e.moneda.clone(),
                    umbral_porcentaje: e.umbral_porcentaje,
                    anio_mes_inicio: e.anio_mes.clone(),
                });
            }
            EventoLibro::PresupuestoQuitado(_) => {
                vigente = None;
            }
            _ => {}
        }
    }

    vigente
}

/// Proyecta todos los presupuestos vigentes para un mes específico (`YYYY-MM`),
/// ordenados de forma determinista por `categoria_id`.
pub fn proyectar_presupuestos_mes(
    eventos: &[EventoLibro],
    anio_mes: &str,
) -> Vec<PresupuestoVigente> {
    let mut ordenados = eventos.to_vec();
    ordenar_eventos_canonicamente(&mut ordenados);

    let mut vistos = HashSet::new();
    let mut eventos_presupuesto: Vec<(&str, usize, &EventoLibro)> = Vec::new();
    for (idx, evento) in ordenados.iter().enumerate() {
        if !vistos.insert(evento.id()) {
            continue;
        }
        match evento {
            EventoLibro::PresupuestoDefinido(e) if e.anio_mes.as_str() <= anio_mes => {
                eventos_presupuesto.push((e.anio_mes.as_str(), idx, evento));
            }
            EventoLibro::PresupuestoQuitado(e) if e.anio_mes.as_str() <= anio_mes => {
                eventos_presupuesto.push((e.anio_mes.as_str(), idx, evento));
            }
            _ => {}
        }
    }
    eventos_presupuesto.sort_by(|a, b| a.0.cmp(b.0).then_with(|| a.1.cmp(&b.1)));

    let mut por_categoria: BTreeMap<String, Option<PresupuestoVigente>> = BTreeMap::new();
    for (_, _, evento) in eventos_presupuesto {
        match evento {
            EventoLibro::PresupuestoDefinido(e) => {
                por_categoria.insert(
                    e.categoria_id.clone(),
                    Some(PresupuestoVigente {
                        categoria_id: e.categoria_id.clone(),
                        monto_limite: e.monto_limite,
                        moneda: e.moneda.clone(),
                        umbral_porcentaje: e.umbral_porcentaje,
                        anio_mes_inicio: e.anio_mes.clone(),
                    }),
                );
            }
            EventoLibro::PresupuestoQuitado(e) => {
                por_categoria.insert(e.categoria_id.clone(), None);
            }
            _ => {}
        }
    }

    por_categoria.into_values().flatten().collect()
}
