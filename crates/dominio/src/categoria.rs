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
}

impl Categoria {
    pub fn nueva_base(id: &'static str, nombre: &'static str, tipo: TipoCategoria) -> Self {
        Self {
            id: id.to_string(),
            nombre: nombre.to_string(),
            es_personalizada: false,
            tipo,
        }
    }

    pub fn nueva_personalizada(id: String, nombre: String, tipo: TipoCategoria) -> Self {
        Self {
            id,
            nombre,
            es_personalizada: true,
            tipo,
        }
    }

    /// Indica si la categoría es de fábrica (base inmutable).
    pub fn es_base(&self) -> bool {
        !self.es_personalizada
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
