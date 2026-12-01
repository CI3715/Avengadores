use serde::{Deserialize, Serialize};

use crate::errores::ErrorDominio;

/// Tipo de categoría según el SRS (Entrega 3)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TipoCategoria {
    Ingreso,
    Gasto,
}

impl TipoCategoria {
    pub fn as_str(&self) -> &'static str {
        match self {
            TipoCategoria::Ingreso => "ingreso",
            TipoCategoria::Gasto => "gasto",
        }
    }
}

impl std::fmt::Display for TipoCategoria {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Categoria {
    pub id: String,
    pub nombre: String,
    pub es_personalizada: bool,
    pub tipo: TipoCategoria,
    #[serde(default)]
    pub padre_id: Option<String>,
    #[serde(default)]
    pub archivada: bool,
}

impl Categoria {
    pub fn nueva_base(id: &'static str, nombre: &'static str, tipo: TipoCategoria) -> Self {
        Self {
            id: id.to_string(),
            nombre: nombre.to_string(),
            es_personalizada: false,
            tipo,
            padre_id: None,
            archivada: false,
        }
    }

    pub fn nueva_personalizada(id: String, nombre: String, tipo: TipoCategoria) -> Self {
        Self {
            id,
            nombre,
            es_personalizada: true,
            tipo,
            padre_id: None,
            archivada: false,
        }
    }

    /// Crea una subcategoría personalizada validando jerarquía de máximo 2 niveles,
    /// nombre no vacío y herencia automática del tipo del padre (RF-LIB-07).
    pub fn nueva_subcategoria(
        id: String,
        nombre: String,
        padre: &Categoria,
    ) -> Result<Self, ErrorDominio> {
        validar_nombre_categoria(&nombre)?;
        validar_jerarquia_categoria(Some(padre), None)?;
        Ok(Self {
            id,
            nombre: nombre.trim().to_string(),
            es_personalizada: true,
            tipo: padre.tipo,
            padre_id: Some(padre.id.clone()),
            archivada: false,
        })
    }

    /// Indica si la categoría es de fábrica (base inmutable).
    pub fn es_base(&self) -> bool {
        !self.es_personalizada
    }

    /// Indica si la categoría es una subcategoría (nivel 2).
    pub fn es_subcategoria(&self) -> bool {
        self.padre_id.is_some()
    }

    /// Regla de Negocio: Las categorías base son de fábrica y no pueden eliminarse.
    pub fn validar_eliminacion(&self) -> Result<(), ErrorDominio> {
        if self.es_base() {
            Err(ErrorDominio::CategoriaBaseInmutable)
        } else {
            Ok(())
        }
    }

    /// Regla de Negocio: Las categorías base son de fábrica y no pueden modificarse.
    pub fn validar_modificacion(&self) -> Result<(), ErrorDominio> {
        if self.es_base() {
            Err(ErrorDominio::CategoriaBaseInmutable)
        } else {
            Ok(())
        }
    }
}

/// Catálogo base inmutable de 11 categorías de fábrica del SRS (Sección 2.1).
pub fn catalogo_categorias_base() -> Vec<Categoria> {
    vec![
        Categoria::nueva_base("cat-alim", "Alimentación", TipoCategoria::Gasto),
        Categoria::nueva_base("cat-trans", "Transporte", TipoCategoria::Gasto),
        Categoria::nueva_base("cat-viv", "Vivienda", TipoCategoria::Gasto),
        Categoria::nueva_base("cat-serv", "Servicios", TipoCategoria::Gasto),
        Categoria::nueva_base("cat-salud", "Salud", TipoCategoria::Gasto),
        Categoria::nueva_base("cat-educ", "Educación", TipoCategoria::Gasto),
        Categoria::nueva_base("cat-entre", "Entretenimiento", TipoCategoria::Gasto),
        Categoria::nueva_base("cat-ropa", "Ropa", TipoCategoria::Gasto),
        Categoria::nueva_base(
            "cat-salario",
            "Salario / Ingresos Laborales",
            TipoCategoria::Ingreso,
        ),
        Categoria::nueva_base("cat-inv", "Inversiones", TipoCategoria::Ingreso),
        Categoria::nueva_base("cat-otros", "Otros", TipoCategoria::Gasto),
    ]
}

/// Busca una categoría en el catálogo base por su ID.
pub fn buscar_categoria_base(id: &str) -> Option<Categoria> {
    catalogo_categorias_base().into_iter().find(|c| c.id == id)
}

/// Determina si un identificador corresponde a una categoría base de fábrica.
pub fn es_categoria_base(id: &str) -> bool {
    buscar_categoria_base(id).is_some()
}

/// Normaliza un texto de categoría o descripción de compra de forma pura y determinista (RF-LIB-07, RF-INF-06):
/// - Convierte a minúsculas
/// - Elimina acentos y diacríticos (`áéíóúüñ` -> `aeiouun`)
/// - Reemplaza signos de puntuación y símbolos por espacio
/// - Colapsa múltiples espacios en uno solo y recorta extremos (`trim`)
pub fn normalizar_texto(texto: &str) -> String {
    let mut limpio = String::with_capacity(texto.len());
    for c in texto.to_lowercase().chars() {
        // Ignorar marcas diacríticas combinadas Unicode si aparecen descompuestas (NFD)
        if ('\u{0300}'..='\u{036f}').contains(&c) {
            continue;
        }
        let sin_acento = match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        };
        if sin_acento.is_alphanumeric() {
            limpio.push(sin_acento);
        } else {
            limpio.push(' ');
        }
    }
    limpio.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Valida que el nombre de la categoría no esté vacío ni compuesto solo por espacios/signos.
pub fn validar_nombre_categoria(nombre: &str) -> Result<(), ErrorDominio> {
    if normalizar_texto(nombre).is_empty() {
        return Err(ErrorDominio::CategoriaInvalida {
            campo: "nombre",
            mensaje: "Escribe un nombre para la categoría.".to_string(),
        });
    }
    Ok(())
}

/// Valida las reglas de jerarquía de 2 niveles para categorías y subcategorías (RF-LIB-07, RNF-18):
/// - No se permite crear una subcategoría dentro de otra subcategoría (tercer nivel).
/// - Si se especifica `tipo_solicitado`, la subcategoría debe coincidir con el tipo del padre.
pub fn validar_jerarquia_categoria(
    padre: Option<&Categoria>,
    tipo_solicitado: Option<TipoCategoria>,
) -> Result<(), ErrorDominio> {
    if let Some(categoria_padre) = padre {
        if categoria_padre.padre_id.is_some() {
            return Err(ErrorDominio::CategoriaTercerNivel);
        }
        if let Some(tipo) = tipo_solicitado {
            if tipo != categoria_padre.tipo {
                return Err(ErrorDominio::TipoSubcategoriaInvalido {
                    esperado: categoria_padre.tipo,
                });
            }
        }
    }
    Ok(())
}

/// Valida que no exista otra categoría hermana (mismo `padre_id`) con el mismo nombre normalizado.
/// El mismo nombre sí puede repetirse bajo categorías padre distintas.
pub fn validar_hermanas_sin_duplicado<'a>(
    nombre: &str,
    padre_id: Option<&str>,
    existentes: impl IntoIterator<Item = &'a Categoria>,
    excluir_id: Option<&str>,
) -> Result<(), ErrorDominio> {
    validar_nombre_categoria(nombre)?;
    let normalizado = normalizar_texto(nombre);

    let duplicada = existentes.into_iter().any(|cat| {
        excluir_id != Some(cat.id.as_str())
            && cat.padre_id.as_deref() == padre_id
            && normalizar_texto(&cat.nombre) == normalizado
    });

    if duplicada {
        return Err(ErrorDominio::CategoriaHermanaDuplicada {
            campo: "nombre",
            nombre: nombre.trim().to_string(),
        });
    }

    Ok(())
}

/// Valida si una categoría puede eliminarse (RF-LIB-07, RNF-18):
/// - Las categorías base son inmutables.
/// - No se puede eliminar si tuvo movimientos o presupuestos asociados.
pub fn validar_eliminacion_categoria(
    categoria: &Categoria,
    tiene_movimientos: bool,
    tiene_presupuesto: bool,
) -> Result<(), ErrorDominio> {
    categoria.validar_eliminacion()?;
    if tiene_movimientos || tiene_presupuesto {
        return Err(ErrorDominio::CategoriaConMovimientosOPresupuesto);
    }
    Ok(())
}
