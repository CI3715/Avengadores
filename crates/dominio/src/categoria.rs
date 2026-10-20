use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Categoria {
    pub id: String,
    pub nombre: String,
    pub es_personalizada: bool,
}

impl Categoria {
    pub fn nueva_base(id: &'static str, nombre: &'static str) -> Self {
        Self {
            id: id.to_string(),
            nombre: nombre.to_string(),
            es_personalizada: false,
        }
    }

    pub fn nueva_personalizada(id: String, nombre: String) -> Self {
        Self {
            id,
            nombre,
            es_personalizada: true,
        }
    }
}

/// Catálogo base inmutable de 11 categorías de fábrica del SRS (Sección 2.1).
pub fn catalogo_categorias_base() -> Vec<Categoria> {
    vec![
        Categoria::nueva_base("cat-alim", "Alimentación"),
        Categoria::nueva_base("cat-trans", "Transporte"),
        Categoria::nueva_base("cat-viv", "Vivienda"),
        Categoria::nueva_base("cat-serv", "Servicios"),
        Categoria::nueva_base("cat-salud", "Salud"),
        Categoria::nueva_base("cat-educ", "Educación"),
        Categoria::nueva_base("cat-entre", "Entretenimiento"),
        Categoria::nueva_base("cat-ropa", "Ropa"),
        Categoria::nueva_base("cat-salario", "Salario / Ingresos Laborales"),
        Categoria::nueva_base("cat-inv", "Inversiones"),
        Categoria::nueva_base("cat-otros", "Otros"),
    ]
}
