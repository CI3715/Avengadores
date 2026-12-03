use dominio::{
    validar_hermanas_sin_duplicado, validar_jerarquia_categoria, validar_nombre_categoria,
    Categoria, CategoriaCreada, EventoLibro, TipoCategoria,
};

use crate::{
    dtos::{CategoriaDto, CrearCategoriaDto},
    errores::ErrorAplicacion,
    proyeccion_e9::{proyectar_categorias, CategoriaProyectada},
    puertos::{GeneradorId, Reloj, RepositorioLibro},
};

pub struct ListarCategoriasUseCase<'a, R: RepositorioLibro> {
    pub repo: &'a R,
}

impl<'a, R: RepositorioLibro> ListarCategoriasUseCase<'a, R> {
    pub fn nuevo(repo: &'a R) -> Self {
        Self { repo }
    }

    /// El catálogo para nuevos movimientos muestra las categorías activas.
    pub fn ejecutar(&self) -> Result<Vec<CategoriaDto>, ErrorAplicacion> {
        self.ejecutar_con_archivadas(false)
    }

    pub fn ejecutar_con_archivadas(
        &self,
        incluir_archivadas: bool,
    ) -> Result<Vec<CategoriaDto>, ErrorAplicacion> {
        let eventos = self.repo.listar_eventos()?;
        Ok(proyectar_categorias(&eventos)
            .into_iter()
            .filter(|categoria| incluir_archivadas || !categoria.archivada)
            .map(categoria_a_dto)
            .collect())
    }
}

/// Conserva el contrato de los llamadores anteriores.
/// La jerarquía se recibe mediante ejecutar_con_padre.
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
        self.ejecutar_con_padre(cmd, None)
    }

    /// Entrada usada por los comandos que reciben el DTO con padre_id.
    pub fn ejecutar_dto(
        &mut self,
        dto: CrearCategoriaDto,
    ) -> Result<CategoriaDto, ErrorAplicacion> {
        let padre_id = dto.padre_id.clone();
        self.ejecutar_con_padre(dto.into(), padre_id.as_deref())
    }

    pub fn ejecutar_con_padre(
        &mut self,
        cmd: CrearCategoriaCmd,
        padre_id: Option<&str>,
    ) -> Result<CategoriaDto, ErrorAplicacion> {
        validar_nombre_categoria(&cmd.nombre)?;

        let eventos = self.repo.listar_eventos()?;
        let categorias = proyectar_categorias(&eventos);

        let padre_id = padre_id.map(str::trim);
        let padre = match padre_id {
            Some(id) => {
                let categoria = buscar_categoria(&categorias, id)?;
                if categoria.archivada {
                    return Err(error_categoria(
                        "padre_id",
                        "No se pueden crear subcategorías de una categoría archivada.",
                    ));
                }
                Some(categoria.a_categoria())
            }
            None => None,
        };

        let tipo_solicitado = interpretar_tipo(&cmd.tipo)?;
        validar_jerarquia_categoria(padre.as_ref(), tipo_solicitado)?;

        let tipo = padre
            .as_ref()
            .map(|categoria| categoria.tipo)
            .or(tipo_solicitado)
            .unwrap_or(TipoCategoria::Gasto);

        let activas: Vec<Categoria> = categorias
            .iter()
            .filter(|categoria| !categoria.archivada)
            .map(CategoriaProyectada::a_categoria)
            .collect();

        validar_hermanas_sin_duplicado(&cmd.nombre, padre_id, activas.iter(), None)?;

        let id = self.generador_id.nuevo_id();
        let nombre = cmd.nombre.trim().to_string();

        self.repo
            .guardar_evento(&EventoLibro::CategoriaCreada(CategoriaCreada {
                id,
                nombre: nombre.clone(),
                tipo,
                padre_id: padre_id.map(str::to_string),
                timestamp: self.reloj.ahora(),
                dispositivo_origen: self.dispositivo.clone(),
            }))?;

        Ok(CategoriaDto {
            id: id.to_string(),
            nombre,
            es_personalizada: true,
            tipo: tipo.as_str().to_string(),
            padre_id: padre_id.map(str::to_string),
            archivada: false,
            tiene_nombre_duplicado: false,
        })
    }
}

pub(crate) fn categoria_a_dto(categoria: CategoriaProyectada) -> CategoriaDto {
    CategoriaDto {
        id: categoria.id,
        nombre: categoria.nombre,
        es_personalizada: categoria.es_personalizada,
        tipo: categoria.tipo.as_str().to_string(),
        padre_id: categoria.padre_id,
        archivada: categoria.archivada,
        tiene_nombre_duplicado: categoria.tiene_nombre_duplicado,
    }
}

pub(crate) fn buscar_categoria<'a>(
    categorias: &'a [CategoriaProyectada],
    id: &str,
) -> Result<&'a CategoriaProyectada, ErrorAplicacion> {
    categorias
        .iter()
        .find(|categoria| categoria.id == id)
        .ok_or_else(|| error_categoria("categoria_id", "La categoría indicada no existe."))
}

pub(crate) fn error_categoria(campo: &'static str, mensaje: &str) -> ErrorAplicacion {
    ErrorAplicacion::Validacion {
        campo,
        mensaje: mensaje.to_string(),
    }
}

fn interpretar_tipo(tipo: &str) -> Result<Option<TipoCategoria>, ErrorAplicacion> {
    match tipo.trim().to_lowercase().as_str() {
        "" => Ok(None),
        "gasto" => Ok(Some(TipoCategoria::Gasto)),
        "ingreso" => Ok(Some(TipoCategoria::Ingreso)),
        _ => Err(error_categoria(
            "tipo",
            "El tipo de categoría debe ser ingreso o gasto.",
        )),
    }
}

pub struct RenombrarCategoriaUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> RenombrarCategoriaUseCase<'a, R, C, G> {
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
        categoria_id: &str,
        nuevo_nombre: &str,
    ) -> Result<CategoriaDto, ErrorAplicacion> {
        let eventos = self.repo.listar_eventos()?;
        let categorias = proyectar_categorias(&eventos);
        let categoria = buscar_categoria(&categorias, categoria_id.trim())?;
        categoria.a_categoria().validar_modificacion()?;

        if categoria.archivada {
            return Err(error_categoria(
                "categoria_id",
                "La categoría está archivada.",
            ));
        }

        let activas: Vec<Categoria> = categorias
            .iter()
            .filter(|categoria| !categoria.archivada)
            .map(CategoriaProyectada::a_categoria)
            .collect();

        validar_hermanas_sin_duplicado(
            nuevo_nombre,
            categoria.padre_id.as_deref(),
            activas.iter(),
            Some(categoria.id.as_str()),
        )?;

        let nombre = nuevo_nombre.trim();
        let mut actualizada = categoria.clone();

        if categoria.nombre != nombre {
            self.repo.guardar_evento(&EventoLibro::CategoriaRenombrada(
                dominio::CategoriaRenombrada {
                    id: self.generador_id.nuevo_id(),
                    categoria_id: categoria.id.clone(),
                    nuevo_nombre: nombre.to_string(),
                    timestamp: self.reloj.ahora(),
                    dispositivo_origen: self.dispositivo.clone(),
                },
            ))?;
            actualizada.nombre = nombre.to_string();
            actualizada.tiene_nombre_duplicado = false;
        }

        Ok(categoria_a_dto(actualizada))
    }
}

pub struct ArchivarCategoriaUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> ArchivarCategoriaUseCase<'a, R, C, G> {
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

    pub fn ejecutar(&mut self, categoria_id: &str) -> Result<(), ErrorAplicacion> {
        let eventos = self.repo.listar_eventos()?;
        let categorias = proyectar_categorias(&eventos);
        let categoria = buscar_categoria(&categorias, categoria_id.trim())?;
        categoria.a_categoria().validar_modificacion()?;

        if categoria.archivada {
            return Ok(());
        }

        // La proyección aplica este evento también a las subcategorías.
        self.repo.guardar_evento(&EventoLibro::CategoriaArchivada(
            dominio::CategoriaArchivada {
                id: self.generador_id.nuevo_id(),
                categoria_id: categoria.id.clone(),
                timestamp: self.reloj.ahora(),
                dispositivo_origen: self.dispositivo.clone(),
            },
        ))
    }
}

pub struct EliminarCategoriaUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> EliminarCategoriaUseCase<'a, R, C, G> {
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

    pub fn ejecutar(&mut self, categoria_id: &str) -> Result<(), ErrorAplicacion> {
        let eventos = self.repo.listar_eventos()?;
        let categorias = proyectar_categorias(&eventos);
        let categoria = buscar_categoria(&categorias, categoria_id.trim())?;

        dominio::validar_eliminacion_categoria(
            &categoria.a_categoria(),
            categoria.tiene_movimientos_o_presupuesto,
            categoria.tiene_movimientos_o_presupuesto,
        )?;

        // Evita dejar subcategorías con un padre inexistente.
        if categorias
            .iter()
            .any(|hija| hija.padre_id.as_deref() == Some(categoria.id.as_str()))
        {
            return Err(error_categoria(
                "categoria_id",
                "La categoría tiene subcategorías. Puedes archivarla con sus subcategorías.",
            ));
        }

        self.repo.guardar_evento(&EventoLibro::CategoriaEliminada(
            dominio::CategoriaEliminada {
                id: self.generador_id.nuevo_id(),
                categoria_id: categoria.id.clone(),
                timestamp: self.reloj.ahora(),
                dispositivo_origen: self.dispositivo.clone(),
            },
        ))
    }
}
