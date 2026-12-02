use std::collections::{BTreeMap, HashMap, HashSet};

use dominio::{
    normalizar_texto, ordenar_eventos_canonicamente, EventoLibro, TipoCategoria, TipoMovimiento,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errores::ErrorAplicacion;
use crate::proyeccion_e9::{proyectar_categorias, CategoriaProyectada};
use crate::puertos::RepositorioLibro;

/// Palabras vacías en español excluidas al extraer términos significativos (RF-INF-06).
const STOPWORDS_ES: &[&str] = &[
    "de", "con", "para", "del", "los", "las", "por", "una", "uno", "que", "sin",
];

/// Diccionario estático de fábrica: `(palabra_clave_normalizada, categoria_base_id, subcategoria_opcional)`.
/// Nunca incluye `"cat-otros"` ni categorías de ingreso (RF-INF-06).
const DICCIONARIO_FABRICA: &[(&str, &str, &str)] = &[
    // Salud
    ("farmacia", "cat-salud", ""),
    ("medicina", "cat-salud", ""),
    ("medicinas", "cat-salud", ""),
    ("medicamento", "cat-salud", ""),
    ("medicamentos", "cat-salud", ""),
    ("medico", "cat-salud", ""),
    ("consulta", "cat-salud", ""),
    ("clinica", "cat-salud", ""),
    ("hospital", "cat-salud", ""),
    ("odontologo", "cat-salud", ""),
    ("laboratorio", "cat-salud", ""),
    // Transporte
    ("gasolina", "cat-trans", "Gasolina"),
    ("combustible", "cat-trans", "Gasolina"),
    ("taxi", "cat-trans", "Taxi"),
    ("uber", "cat-trans", "Taxi"),
    ("ridery", "cat-trans", "Taxi"),
    ("yummy", "cat-trans", "Taxi"),
    ("transporte", "cat-trans", ""),
    ("pasaje", "cat-trans", ""),
    ("metro", "cat-trans", ""),
    ("autobus", "cat-trans", ""),
    ("estacionamiento", "cat-trans", ""),
    ("peaje", "cat-trans", ""),
    // Alimentación
    ("supermercado", "cat-alim", "Mercado"),
    ("mercado", "cat-alim", "Mercado"),
    ("abasto", "cat-alim", "Mercado"),
    ("bodegon", "cat-alim", "Mercado"),
    ("panaderia", "cat-alim", "Mercado"),
    ("carniceria", "cat-alim", "Mercado"),
    ("fruteria", "cat-alim", "Mercado"),
    ("verduras", "cat-alim", "Mercado"),
    ("restaurante", "cat-alim", "Restaurantes"),
    ("restaurantes", "cat-alim", "Restaurantes"),
    ("almuerzo", "cat-alim", "Restaurantes"),
    ("cena", "cat-alim", "Restaurantes"),
    ("desayuno", "cat-alim", "Restaurantes"),
    ("pizza", "cat-alim", "Restaurantes"),
    ("hamburguesa", "cat-alim", "Restaurantes"),
    ("cafeteria", "cat-alim", "Restaurantes"),
    ("cafe", "cat-alim", "Restaurantes"),
    ("delivery", "cat-alim", "Delivery"),
    ("comida", "cat-alim", ""),
    ("alimentacion", "cat-alim", ""),
    // Vivienda
    ("alquiler", "cat-viv", ""),
    ("arriendo", "cat-viv", ""),
    ("condominio", "cat-viv", ""),
    ("hipoteca", "cat-viv", ""),
    // Servicios
    ("electricidad", "cat-serv", ""),
    ("agua", "cat-serv", ""),
    ("internet", "cat-serv", ""),
    ("telefono", "cat-serv", ""),
    ("celular", "cat-serv", ""),
    ("cable", "cat-serv", ""),
    // Educación
    ("universidad", "cat-educ", ""),
    ("colegio", "cat-educ", ""),
    ("curso", "cat-educ", ""),
    ("matricula", "cat-educ", ""),
    ("libreria", "cat-educ", ""),
    // Entretenimiento
    ("cine", "cat-entre", ""),
    ("concierto", "cat-entre", ""),
    ("netflix", "cat-entre", ""),
    ("spotify", "cat-entre", ""),
    ("teatro", "cat-entre", ""),
    ("videojuego", "cat-entre", ""),
    // Ropa
    ("ropa", "cat-ropa", ""),
    ("zapatos", "cat-ropa", ""),
    ("camisa", "cat-ropa", ""),
    ("pantalon", "cat-ropa", ""),
    ("vestido", "cat-ropa", ""),
];

/// Origen que explica qué regla del motor determinista produjo la sugerencia (RF-INF-06).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrigenSugerencia {
    HistorialExacto,
    PalabrasEnComun,
    DiccionarioFabrica,
    CorreccionUsuario,
}

/// DTO de respuesta de sugerencia automática alineado con el contrato del frontend (`SugerenciaCategoria`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SugerenciaCategoriaDto {
    pub categoria_id: String,
    pub categoria_nombre: String,
    pub subcategoria_id: Option<String>,
    pub subcategoria_nombre: Option<String>,
    pub etiqueta_completa: String,
    pub motivo: String,
    pub origen: OrigenSugerencia,
}

impl SugerenciaCategoriaDto {
    /// Identificador efectivo de la categoría o subcategoría sugerida para clasificar un gasto.
    pub fn id_destino(&self) -> &str {
        self.subcategoria_id
            .as_deref()
            .unwrap_or(&self.categoria_id)
    }
}

// =========================================================================
// Funciones puras atómicas de sugerencia (ADR-017)
// =========================================================================

/// Extrae palabras significativas de un texto previamente normalizado:
/// divide por espacios, filtra palabras de menos de 3 caracteres y excluye stopwords en español.
pub fn extraer_palabras_significativas(texto_normalizado: &str) -> Vec<String> {
    texto_normalizado
        .split_whitespace()
        .filter(|palabra| palabra.chars().count() >= 3 && !STOPWORDS_ES.contains(palabra))
        .map(String::from)
        .collect()
}

/// Busca palabras clave en el diccionario estático de fábrica retornando
/// `Some((cat_base_id, subcat_nombre))` o `None` si ninguna palabra coincide.
pub fn buscar_en_diccionario_fabrica(palabras: &[String]) -> Option<(&'static str, &'static str)> {
    buscar_en_diccionario_con_palabra(palabras)
        .map(|(_, base_id, sub_nombre)| (base_id, sub_nombre))
}

fn buscar_en_diccionario_con_palabra(
    palabras: &[String],
) -> Option<(&str, &'static str, &'static str)> {
    for palabra in palabras {
        if let Some((_, cat_base_id, subcat_nombre)) = DICCIONARIO_FABRICA
            .iter()
            .find(|(clave, _, _)| *clave == palabra.as_str())
        {
            return Some((palabra.as_str(), *cat_base_id, *subcat_nombre));
        }
    }
    None
}

/// Resuelve la categoría ganadora a partir de ternas `(categoria_id, frecuencia, ultimo_timestamp)`.
/// Elige la de mayor frecuencia y desempata a favor del mayor `ultimo_timestamp` (más reciente).
pub fn resolver_empate_categoria(conteos: &[(String, usize, i64)]) -> Option<String> {
    conteos
        .iter()
        .filter(|(_, frecuencia, _)| *frecuencia > 0)
        .max_by(|a, b| {
            a.1.cmp(&b.1)
                .then_with(|| a.2.cmp(&b.2))
                .then_with(|| b.0.cmp(&a.0))
        })
        .map(|(cat_id, _, _)| cat_id.clone())
}

// =========================================================================
// Índice ligero en memoria para respuesta < 200 ms con 50k movimientos
// =========================================================================

#[derive(Debug, Clone)]
struct EstadisticaCategoria {
    frecuencia: usize,
    ultimo_timestamp: i64,
    ejemplo_descripcion: String,
    fue_corregido: bool,
}

#[derive(Debug, Clone)]
struct GastoManualVigente {
    categoria_id: String,
    descripcion: String,
    timestamp_ms: i64,
    fue_corregido: bool,
}

/// Índice invertido ligero en memoria de categorías activas y gastos manuales previos (RF-INF-06).
///
/// Evita releer y deserializar decenas de miles de eventos en cada pulsación de tecla,
/// respondiendo consultas en sub-milisegundos incluso con 50.000 movimientos.
#[derive(Debug, Clone, Default)]
pub struct IndiceSugerencias {
    /// Catálogo proyectado en orden canónico para resolver nombres y jerarquía padre -> subcategoría.
    categorias_ordenadas: Vec<CategoriaProyectada>,
    /// Mapa rápido por ID de todas las categorías proyectadas.
    categorias_por_id: HashMap<String, CategoriaProyectada>,
    /// Mapa de texto normalizado exacto -> estadísticas por categoría activa de gasto.
    exactos: HashMap<String, BTreeMap<String, EstadisticaCategoria>>,
    /// Índice invertido de palabra significativa -> estadísticas por categoría activa de gasto.
    por_palabra: HashMap<String, BTreeMap<String, EstadisticaCategoria>>,
}

impl IndiceSugerencias {
    /// Construye el índice determinista en memoria a partir del historial de eventos del libro.
    pub fn construir(eventos: &[EventoLibro]) -> Self {
        let categorias_ordenadas = proyectar_categorias(eventos);
        let categorias_por_id: HashMap<String, CategoriaProyectada> = categorias_ordenadas
            .iter()
            .cloned()
            .map(|c| (c.id.clone(), c))
            .collect();

        let mut ordenados = eventos.to_vec();
        ordenar_eventos_canonicamente(&mut ordenados);

        let mut gastos: Vec<GastoManualVigente> = Vec::new();
        let mut pos_por_id: HashMap<Uuid, usize> = HashMap::new();
        let mut eventos_vistos: HashSet<Uuid> = HashSet::new();

        for evento in &ordenados {
            if !eventos_vistos.insert(evento.id()) {
                continue;
            }
            match evento {
                EventoLibro::MovimientoRegistrado(m) if m.tipo == TipoMovimiento::Gasto => {
                    let idx = gastos.len();
                    gastos.push(GastoManualVigente {
                        categoria_id: m.categoria_id.clone(),
                        descripcion: m.descripcion.clone(),
                        timestamp_ms: m.timestamp.timestamp_millis(),
                        fue_corregido: false,
                    });
                    pos_por_id.insert(m.id, idx);
                }
                EventoLibro::MovimientoCorregido(c) => {
                    if let Some(&idx) = pos_por_id.get(&c.movimiento_original_id) {
                        let mov = &mut gastos[idx];
                        if let Some(nueva_cat) = &c.nueva_categoria_id {
                            mov.categoria_id = nueva_cat.clone();
                            mov.fue_corregido = true;
                        }
                        if let Some(nueva_desc) = &c.nueva_descripcion {
                            mov.descripcion = nueva_desc.clone();
                        }
                        if c.nueva_categoria_id.is_some() || c.nueva_descripcion.is_some() {
                            mov.timestamp_ms = c.timestamp.timestamp_millis();
                        }
                    }
                }
                _ => {}
            }
        }

        let mut exactos: HashMap<String, BTreeMap<String, EstadisticaCategoria>> = HashMap::new();
        let mut por_palabra: HashMap<String, BTreeMap<String, EstadisticaCategoria>> =
            HashMap::new();

        for gasto in gastos {
            if !es_categoria_gasto_activa(&gasto.categoria_id, &categorias_por_id) {
                continue;
            }

            let texto_norm = normalizar_texto(&gasto.descripcion);
            if texto_norm.is_empty() {
                continue;
            }

            let desc_limpia = gasto.descripcion.trim().to_string();

            // 1. Indexar coincidencia exacta
            actualizar_estadistica(
                exactos
                    .entry(texto_norm.clone())
                    .or_default()
                    .entry(gasto.categoria_id.clone()),
                1,
                gasto.timestamp_ms,
                &desc_limpia,
                gasto.fue_corregido,
            );

            // 2. Indexar palabras significativas únicas del gasto
            let mut palabras_vistas = HashSet::new();
            for palabra in extraer_palabras_significativas(&texto_norm) {
                if palabras_vistas.insert(palabra.clone()) {
                    actualizar_estadistica(
                        por_palabra
                            .entry(palabra)
                            .or_default()
                            .entry(gasto.categoria_id.clone()),
                        1,
                        gasto.timestamp_ms,
                        &desc_limpia,
                        gasto.fue_corregido,
                    );
                }
            }
        }

        Self {
            categorias_ordenadas,
            categorias_por_id,
            exactos,
            por_palabra,
        }
    }

    /// Ejecuta el motor determinista de sugerencia en los 5 pasos de la especificación (RF-INF-06).
    pub fn sugerir(&self, texto_entrada: &str) -> Option<SugerenciaCategoriaDto> {
        // Paso 1: Normalizar texto de entrada
        let texto_norm = normalizar_texto(texto_entrada);
        if texto_norm.is_empty() {
            return None;
        }

        // Paso 2: Historial, coincidencia exacta
        if let Some(mapa_cats) = self.exactos.get(&texto_norm) {
            let conteos: Vec<(String, usize, i64)> = mapa_cats
                .iter()
                .filter(|(cid, _)| es_categoria_gasto_activa(cid, &self.categorias_por_id))
                .map(|(cid, est)| (cid.clone(), est.frecuencia, est.ultimo_timestamp))
                .collect();

            if let Some(ganadora_id) = resolver_empate_categoria(&conteos) {
                if let Some(est) = mapa_cats.get(&ganadora_id) {
                    let origen = if est.fue_corregido {
                        OrigenSugerencia::CorreccionUsuario
                    } else {
                        OrigenSugerencia::HistorialExacto
                    };
                    let motivo = format!(
                        "Coincidencia exacta tras normalizar (la usaste en «{}»)",
                        est.ejemplo_descripcion
                    );
                    if let Some(dto) = self.construir_dto(&ganadora_id, motivo, origen) {
                        return Some(dto);
                    }
                }
            }
        }

        // Extraer palabras significativas únicas preservando orden de aparición
        let palabras_raw = extraer_palabras_significativas(&texto_norm);
        let mut vistas = HashSet::new();
        let palabras_unicas: Vec<String> = palabras_raw
            .into_iter()
            .filter(|p| vistas.insert(p.clone()))
            .collect();

        // Paso 3: Historial, palabras significativas en común
        if !palabras_unicas.is_empty() {
            let mut acumulado: BTreeMap<String, EstadisticaCategoria> = BTreeMap::new();
            for palabra in &palabras_unicas {
                if let Some(mapa_cats) = self.por_palabra.get(palabra) {
                    for (cid, est) in mapa_cats {
                        if !es_categoria_gasto_activa(cid, &self.categorias_por_id) {
                            continue;
                        }
                        actualizar_estadistica(
                            acumulado.entry(cid.clone()),
                            est.frecuencia,
                            est.ultimo_timestamp,
                            &est.ejemplo_descripcion,
                            est.fue_corregido,
                        );
                    }
                }
            }

            let conteos: Vec<(String, usize, i64)> = acumulado
                .iter()
                .map(|(cid, est)| (cid.clone(), est.frecuencia, est.ultimo_timestamp))
                .collect();

            if let Some(ganadora_id) = resolver_empate_categoria(&conteos) {
                if let Some(est) = acumulado.get(&ganadora_id) {
                    let motivo = format!(
                        "Palabra en común con el historial (la usaste en «{}»)",
                        est.ejemplo_descripcion
                    );
                    if let Some(dto) =
                        self.construir_dto(&ganadora_id, motivo, OrigenSugerencia::PalabrasEnComun)
                    {
                        return Some(dto);
                    }
                }
            }
        }

        // Paso 4: Diccionario de fábrica
        if let Some((palabra_clave, cat_base_id, subcat_nombre)) =
            buscar_en_diccionario_con_palabra(&palabras_unicas)
        {
            if es_categoria_gasto_activa(cat_base_id, &self.categorias_por_id) {
                let destino_id = if !subcat_nombre.is_empty() {
                    let sub_norm = normalizar_texto(subcat_nombre);
                    self.categorias_ordenadas
                        .iter()
                        .find(|c| {
                            !c.archivada
                                && c.tipo == TipoCategoria::Gasto
                                && c.padre_id.as_deref() == Some(cat_base_id)
                                && normalizar_texto(&c.nombre) == sub_norm
                        })
                        .map(|sub| sub.id.as_str())
                        .unwrap_or(cat_base_id)
                } else {
                    cat_base_id
                };

                let motivo = format!("Diccionario de fábrica (palabra clave «{}»)", palabra_clave);
                if let Some(dto) =
                    self.construir_dto(destino_id, motivo, OrigenSugerencia::DiccionarioFabrica)
                {
                    return Some(dto);
                }
            }
        }

        // Paso 5: Sin sugerencia (nunca adivinar 'Otros gastos')
        None
    }

    fn construir_dto(
        &self,
        destino_id: &str,
        motivo: String,
        origen: OrigenSugerencia,
    ) -> Option<SugerenciaCategoriaDto> {
        let cat = self.categorias_por_id.get(destino_id)?;
        if cat.archivada || cat.tipo != TipoCategoria::Gasto {
            return None;
        }

        if let Some(padre_id) = &cat.padre_id {
            let padre = self.categorias_por_id.get(padre_id)?;
            if padre.archivada || padre.tipo != TipoCategoria::Gasto {
                return None;
            }
            let etiqueta_completa = format!("{} > {}", padre.nombre, cat.nombre);
            Some(SugerenciaCategoriaDto {
                categoria_id: padre.id.clone(),
                categoria_nombre: padre.nombre.clone(),
                subcategoria_id: Some(cat.id.clone()),
                subcategoria_nombre: Some(cat.nombre.clone()),
                etiqueta_completa,
                motivo,
                origen,
            })
        } else {
            Some(SugerenciaCategoriaDto {
                categoria_id: cat.id.clone(),
                categoria_nombre: cat.nombre.clone(),
                subcategoria_id: None,
                subcategoria_nombre: None,
                etiqueta_completa: cat.nombre.clone(),
                motivo,
                origen,
            })
        }
    }
}

fn es_categoria_gasto_activa(
    categoria_id: &str,
    categorias: &HashMap<String, CategoriaProyectada>,
) -> bool {
    let Some(cat) = categorias.get(categoria_id) else {
        return false;
    };
    if cat.archivada || cat.tipo != TipoCategoria::Gasto {
        return false;
    }
    if let Some(pid) = &cat.padre_id {
        return categorias
            .get(pid)
            .is_some_and(|p| !p.archivada && p.tipo == TipoCategoria::Gasto);
    }
    true
}

fn actualizar_estadistica(
    entrada: std::collections::btree_map::Entry<'_, String, EstadisticaCategoria>,
    incremento: usize,
    timestamp_ms: i64,
    descripcion: &str,
    fue_corregido: bool,
) {
    match entrada {
        std::collections::btree_map::Entry::Occupied(mut occ) => {
            let est = occ.get_mut();
            est.frecuencia += incremento;
            if timestamp_ms >= est.ultimo_timestamp {
                est.ultimo_timestamp = timestamp_ms;
                est.ejemplo_descripcion = descripcion.to_string();
                est.fue_corregido = fue_corregido;
            }
        }
        std::collections::btree_map::Entry::Vacant(vac) => {
            vac.insert(EstadisticaCategoria {
                frecuencia: incremento,
                ultimo_timestamp: timestamp_ms,
                ejemplo_descripcion: descripcion.to_string(),
                fue_corregido,
            });
        }
    }
}

/// Caso de uso SugerirCategoria (RF-INF-06, RNF-02)
/// Permite evaluar sugerencias directamente contra un `RepositorioLibro` en flujos sin caché previa.
pub struct SugerirCategoriaUseCase<'a, R: RepositorioLibro> {
    pub repo: &'a R,
}

impl<'a, R: RepositorioLibro> SugerirCategoriaUseCase<'a, R> {
    pub fn nuevo(repo: &'a R) -> Self {
        Self { repo }
    }

    pub fn ejecutar(&self, texto: &str) -> Result<Option<SugerenciaCategoriaDto>, ErrorAplicacion> {
        if normalizar_texto(texto).is_empty() {
            return Ok(None);
        }
        let eventos = self.repo.listar_eventos()?;
        let indice = IndiceSugerencias::construir(&eventos);
        Ok(indice.sugerir(texto))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extraer_palabras_significativas_filtra_cortas_y_stopwords() {
        let palabras = extraer_palabras_significativas("mercado del sabado con los amigos");
        assert_eq!(palabras, vec!["mercado", "sabado", "amigos"]);

        let vacias = extraer_palabras_significativas("de la el con para por una uno que sin");
        assert!(vacias.is_empty());

        let regalo = extraer_palabras_significativas("regalo para ana");
        assert_eq!(regalo, vec!["regalo", "ana"]);
    }

    #[test]
    fn test_buscar_en_diccionario_fabrica_casos_clave() {
        assert_eq!(
            buscar_en_diccionario_fabrica(&["farmacia".to_string()]),
            Some(("cat-salud", ""))
        );
        assert_eq!(
            buscar_en_diccionario_fabrica(&["bomba".to_string(), "gasolina".to_string()]),
            Some(("cat-trans", "Gasolina"))
        );
        assert_eq!(
            buscar_en_diccionario_fabrica(&["supermercado".to_string()]),
            Some(("cat-alim", "Mercado"))
        );
        assert_eq!(
            buscar_en_diccionario_fabrica(&["regalo".to_string(), "ana".to_string()]),
            None
        );
    }

    #[test]
    fn test_resolver_empate_categoria_frecuencia_y_recencia() {
        // Mayor frecuencia gana aunque tenga menor timestamp
        let conteos = vec![
            ("cat-alim".to_string(), 3, 1_000),
            ("cat-salud".to_string(), 1, 9_000),
        ];
        assert_eq!(
            resolver_empate_categoria(&conteos),
            Some("cat-alim".to_string())
        );

        // En empate de frecuencia, gana el mayor ultimo_timestamp (más reciente)
        let empate = vec![
            ("cat-alim".to_string(), 2, 1_500),
            ("cat-trans".to_string(), 2, 2_500),
            ("cat-salud".to_string(), 2, 2_000),
        ];
        assert_eq!(
            resolver_empate_categoria(&empate),
            Some("cat-trans".to_string())
        );

        assert_eq!(resolver_empate_categoria(&[]), None);
    }
}
