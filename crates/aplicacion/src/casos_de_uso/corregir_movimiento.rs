use chrono::NaiveDate;
use dominio::{catalogo_categorias_base, EventoLibro, Monto, MovimientoCorregido, TipoMovimiento};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::dtos::{formatear_monto, CorregirMovimientoDto, MovimientoDetalleDto};
use crate::errores::ErrorAplicacion;
use crate::puertos::{GeneradorId, Reloj, RepositorioLibro};

pub struct CorregirMovimientoCmd {
    pub cuenta_id: String,
    pub movimiento_original_id: String,
    pub nuevo_monto: Decimal,
    pub nueva_categoria_id: Option<String>,
    pub nueva_descripcion: Option<String>,
    pub nueva_fecha: Option<NaiveDate>,
}

impl From<CorregirMovimientoDto> for CorregirMovimientoCmd {
    fn from(dto: CorregirMovimientoDto) -> Self {
        Self {
            cuenta_id: dto.cuenta_id,
            movimiento_original_id: dto.movimiento_original_id,
            nuevo_monto: dto.nuevo_monto,
            nueva_categoria_id: dto.nueva_categoria_id,
            nueva_descripcion: dto.nueva_descripcion,
            nueva_fecha: dto.nueva_fecha,
        }
    }
}

/// Caso de uso CorregirMovimiento (RF-LIB-06, INV-04, INV-05)
/// Preserva el movimiento original y emite un evento de corrección con delta de ajuste diferencial.
pub struct CorregirMovimientoUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> CorregirMovimientoUseCase<'a, R, C, G> {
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
        cmd: CorregirMovimientoCmd,
    ) -> Result<MovimientoDetalleDto, ErrorAplicacion> {
        let cuenta_id =
            Uuid::parse_str(&cmd.cuenta_id).map_err(|_| ErrorAplicacion::Validacion {
                campo: "cuenta_id",
                mensaje: "El identificador de la cuenta es inválido".into(),
            })?;

        let mov_orig_id = Uuid::parse_str(&cmd.movimiento_original_id).map_err(|_| {
            ErrorAplicacion::Validacion {
                campo: "movimiento_original_id",
                mensaje: "El identificador del movimiento original es inválido".into(),
            }
        })?;

        if self.repo.es_movimiento_de_grupo(&mov_orig_id)? {
            return Err(ErrorAplicacion::Dominio(
                dominio::ErrorDominio::MovimientoDeGrupoNoEditable,
            ));
        }

        // 1. Validar que el nuevo monto no sea negativo (permite 0 si se compensa por completo)
        if cmd.nuevo_monto < Decimal::ZERO {
            return Err(ErrorAplicacion::Validacion {
                campo: "nuevo_monto",
                mensaje: "El nuevo monto del movimiento no puede ser negativo".into(),
            });
        }

        // 2. Obtener eventos y encontrar la cuenta y el movimiento original
        let mut eventos = self.repo.listar_eventos()?;
        dominio::ordenar_eventos_canonicamente(&mut eventos);

        let mut cuenta_creada = None;
        for evento in &eventos {
            if let EventoLibro::CuentaCreada(c) = evento {
                if c.cuenta_id == cuenta_id {
                    cuenta_creada = Some(c.clone());
                    break;
                }
            }
        }

        let cuenta = cuenta_creada.ok_or_else(|| ErrorAplicacion::Validacion {
            campo: "cuenta_id",
            mensaje: "La cuenta especificada no existe".into(),
        })?;

        let mut mov_original = None;
        for evento in &eventos {
            if let EventoLibro::MovimientoRegistrado(m) = evento {
                if m.id == mov_orig_id && m.cuenta_id == cuenta_id {
                    mov_original = Some(m.clone());
                    break;
                }
            }
        }

        let original = mov_original.ok_or_else(|| ErrorAplicacion::Validacion {
            campo: "movimiento_original_id",
            mensaje: "El movimiento a corregir no existe en la cuenta indicada".into(),
        })?;

        // 3. Obtener el monto vigente previo y los campos vigentes (considerando correcciones previas)
        let mut monto_vigente_previo = original.monto.cantidad;
        let mut categoria_id_vigente = original.categoria_id.clone();
        let mut descripcion_vigente = original.descripcion.clone();
        let mut fecha_vigente = original.fecha;

        for evento in &eventos {
            if let EventoLibro::MovimientoCorregido(c) = evento {
                if c.movimiento_original_id == mov_orig_id && c.cuenta_id == cuenta_id {
                    monto_vigente_previo = c.nuevo_monto_vigente.cantidad;
                    if let Some(cat) = &c.nueva_categoria_id {
                        categoria_id_vigente = cat.clone();
                    }
                    if let Some(desc) = &c.nueva_descripcion {
                        descripcion_vigente = desc.clone();
                    }
                    if let Some(fec) = c.nueva_fecha {
                        fecha_vigente = fec;
                    }
                }
            }
        }

        // 4. Validar nueva categoría si se proveyó usando la proyección vigente (MI-04)
        let mut nueva_categoria_id_canonica: Option<String> = None;
        if let Some(nueva_cat) = &cmd.nueva_categoria_id {
            let cat_trim = nueva_cat.trim();
            let categorias = crate::proyeccion_e9::proyectar_categorias(&eventos);
            let tipo_esperado = match original.tipo {
                TipoMovimiento::Ingreso => dominio::TipoCategoria::Ingreso,
                TipoMovimiento::Gasto => dominio::TipoCategoria::Gasto,
            };
            let cat_encontrada = categorias
                .iter()
                .find(|c| c.id == cat_trim)
                .or_else(|| {
                    let mut por_nombre = categorias
                        .iter()
                        .filter(|c| !c.archivada && c.nombre.trim().eq_ignore_ascii_case(cat_trim));
                    let primera = por_nombre.next()?;
                    if por_nombre.next().is_some() {
                        None
                    } else {
                        Some(primera)
                    }
                })
                .ok_or_else(|| ErrorAplicacion::Validacion {
                    campo: "nueva_categoria_id",
                    mensaje: format!("La nueva categoría '{}' no existe o es ambigua", nueva_cat),
                })?;

            if cat_encontrada.archivada {
                return Err(ErrorAplicacion::Validacion {
                    campo: "nueva_categoria_id",
                    mensaje: "No se puede asignar una categoría archivada".into(),
                });
            }
            if cat_encontrada.tipo != tipo_esperado {
                return Err(ErrorAplicacion::Validacion {
                    campo: "nueva_categoria_id",
                    mensaje: "El tipo de la categoría no coincide con el tipo del movimiento".into(),
                });
            }

            categoria_id_vigente = cat_encontrada.id.clone();
            nueva_categoria_id_canonica = Some(cat_encontrada.id.clone());
        }

        // Actualizar descripción y fecha si vienen presentes
        let nueva_descripcion_limpia = cmd
            .nueva_descripcion
            .as_ref()
            .map(|d| d.trim().to_string());
        if let Some(ref nueva_desc) = nueva_descripcion_limpia {
            if nueva_desc.is_empty() {
                return Err(ErrorAplicacion::Validacion {
                    campo: "nueva_descripcion",
                    mensaje: "La descripción no puede estar vacía".into(),
                });
            }
            descripcion_vigente = nueva_desc.clone();
        }
        if let Some(nueva_fec) = cmd.nueva_fecha {
            if nueva_fec > self.reloj.fecha_contable() {
                return Err(ErrorAplicacion::Validacion {
                    campo: "nueva_fecha",
                    mensaje: "La fecha del movimiento no puede ser futura".into(),
                });
            }
            fecha_vigente = nueva_fec;
        }

        // 5. Validar escala y crear nuevo monto vigente
        let nuevo_monto_vigente = Monto::nuevo(cmd.nuevo_monto, cuenta.moneda)?;

        // 6. Calcular delta contable diferencial (Sección 2.2 y 2.4)
        // Gasto: si era 500 y ahora es 50 -> 500 - 50 = +450 (suma a favor del saldo de la cuenta)
        // Ingreso: si era 200 y ahora es 300 -> 300 - 200 = +100
        let delta_cantidad = match original.tipo {
            TipoMovimiento::Gasto => monto_vigente_previo - cmd.nuevo_monto,
            TipoMovimiento::Ingreso => cmd.nuevo_monto - monto_vigente_previo,
        };

        let monto_ajuste = Monto {
            cantidad: delta_cantidad,
            moneda: cuenta.moneda,
        };

        // 7. Generar y guardar evento MovimientoCorregido
        let correccion_id = self.generador_id.nuevo_id();
        let timestamp = self.reloj.ahora();

        let evento_corr = MovimientoCorregido {
            id: correccion_id,
            cuenta_id,
            movimiento_original_id: mov_orig_id,
            monto_ajuste,
            nuevo_monto_vigente,
            nueva_categoria_id: nueva_categoria_id_canonica,
            nueva_descripcion: nueva_descripcion_limpia,
            nueva_fecha: cmd.nueva_fecha,
            timestamp,
            dispositivo_origen: self.dispositivo.clone(),
        };

        self.repo
            .guardar_evento(&EventoLibro::MovimientoCorregido(evento_corr))?;

        // 8. Buscar nombre de la categoría vigente
        let mut nombre_categoria = None;
        for cat in catalogo_categorias_base() {
            if cat.id == categoria_id_vigente {
                nombre_categoria = Some(cat.nombre);
                break;
            }
        }
        if nombre_categoria.is_none() {
            for evento in &eventos {
                if let EventoLibro::CategoriaCreada(cat) = evento {
                    if cat.id.to_string() == categoria_id_vigente
                        || cat
                            .nombre
                            .trim()
                            .eq_ignore_ascii_case(&categoria_id_vigente)
                    {
                        nombre_categoria = Some(cat.nombre.clone());
                        break;
                    }
                }
            }
        }
        let categoria_nombre = nombre_categoria.unwrap_or_else(|| categoria_id_vigente.clone());

        Ok(MovimientoDetalleDto {
            id: original.id.to_string(), // Mantiene el ID del movimiento
            cuenta_id: cuenta_id.to_string(),
            tipo: original.tipo.as_str().into(),
            monto_vigente: nuevo_monto_vigente.cantidad,
            monto_formateado: formatear_monto(original.monto.cantidad, original.monto.moneda),
            monto_vigente_formateado: Some(formatear_monto(
                nuevo_monto_vigente.cantidad,
                nuevo_monto_vigente.moneda,
            )),
            categoria_id: categoria_id_vigente,
            categoria_nombre,
            descripcion: descripcion_vigente,
            fecha: fecha_vigente,
            corregido: true,
            fecha_registro: original.timestamp.to_rfc3339(),
            movimiento_original_id: None,
            es_de_grupo: false,
            avisos_presupuesto: Vec::new(),
            advertencia_presupuesto: None,
            grupo_id: None,
        })
    }
}
