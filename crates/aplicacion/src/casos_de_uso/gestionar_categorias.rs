use dominio::{
    catalogo_categorias_base, CategoriaCreada, ErrorDominio, EventoLibro, TipoCategoria,
};

use crate::dtos::{CategoriaDto, CrearCategoriaDto};
use crate::errores::ErrorAplicacion;
use crate::puertos::{GeneradorId, Reloj, RepositorioLibro};

/// Caso de uso ListarCategorias (RF-LIB-07)
/// Retorna el catálogo unificado: las 11 categorías inmutables de fábrica más las personalizadas creadas.
pub struct ListarCategoriasUseCase<'a, R: RepositorioLibro> {
    pub repo: &'a R,
}

impl<'a, R: RepositorioLibro> ListarCategoriasUseCase<'a, R> {
    pub fn nuevo(repo: &'a R) -> Self {
        Self { repo }
    }

    pub fn ejecutar(&self) -> Result<Vec<CategoriaDto>, ErrorAplicacion> {
        let mut categorias: Vec<CategoriaDto> = catalogo_categorias_base()
            .into_iter()
            .map(|c| CategoriaDto {
                id: c.id,
                nombre: c.nombre,
                es_personalizada: c.es_personalizada,
                tipo: c.tipo.as_str().to_string(),
            })
            .collect();

        let eventos = self.repo.listar_eventos()?;
        for evento in eventos {
            if let EventoLibro::CategoriaCreada(cat) = evento {
                categorias.push(CategoriaDto {
                    id: cat.id.to_string(),
                    nombre: cat.nombre,
                    es_personalizada: true,
                    tipo: cat.tipo.as_str().to_string(),
                });
            }
        }

        Ok(categorias)
    }
}

pub struct CrearCategoriaCmd {
    pub nombre: String,
    pub tipo: String,
}

impl From<CrearCategoriaDto> for CrearCategoriaCmd {
    fn from(dto: CrearCategoriaDto) -> Self {
        Self {
            nombre: dto.nombre,
            tipo: dto.tipo,
        }
    }
}

/// Caso de uso CrearCategoria (RF-LIB-07)
/// Valida unicidad de nombre (case-insensitive) y emite el evento CategoriaCreada.
pub struct CrearCategoriaUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> CrearCategoriaUseCase<'a, R, C, G> {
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

    pub fn ejecutar(&mut self, cmd: CrearCategoriaCmd) -> Result<CategoriaDto, ErrorAplicacion> {
        let nombre_trim = cmd.nombre.trim();
        if nombre_trim.is_empty() {
            return Err(ErrorDominio::NombreVacio { campo: "nombre" }.into());
        }

        let tipo = match cmd.tipo.trim().to_lowercase().as_str() {
            "" | "gasto" => TipoCategoria::Gasto,
            "ingreso" => TipoCategoria::Ingreso,
            otro => {
                return Err(ErrorAplicacion::Validacion {
                    campo: "tipo",
                    mensaje: format!(
                        "El tipo de categoría '{}' no es válido. Debe ser 'ingreso' o 'gasto'.",
                        otro
                    ),
                })
            }
        };

        // 1. Validar contra el catálogo base
        for cat in catalogo_categorias_base() {
            if cat.nombre.trim().eq_ignore_ascii_case(nombre_trim) {
                return Err(ErrorAplicacion::Validacion {
                    campo: "nombre",
                    mensaje: format!(
                        "Ya existe una categoría base con el nombre '{}'",
                        cat.nombre
                    ),
                });
            }
        }

        // 2. Validar contra categorías personalizadas previas
        let eventos = self.repo.listar_eventos()?;
        for evento in &eventos {
            if let EventoLibro::CategoriaCreada(cat) = evento {
                if cat.nombre.trim().eq_ignore_ascii_case(nombre_trim) {
                    return Err(ErrorAplicacion::Validacion {
                        campo: "nombre",
                        mensaje: format!(
                            "Ya existe una categoría personalizada con el nombre '{}'",
                            cat.nombre
                        ),
                    });
                }
            }
        }

        // 3. Emitir evento CategoriaCreada
        let id = self.generador_id.nuevo_id();
        let timestamp = self.reloj.ahora();

        let evento = EventoLibro::CategoriaCreada(CategoriaCreada {
            id,
            nombre: nombre_trim.to_string(),
            tipo,
            padre_id: None,
            timestamp,
            dispositivo_origen: self.dispositivo.clone(),
        });

        self.repo.guardar_evento(&evento)?;

        Ok(CategoriaDto {
            id: id.to_string(),
            nombre: nombre_trim.to_string(),
            es_personalizada: true,
            tipo: tipo.as_str().to_string(),
        })
    }
}
