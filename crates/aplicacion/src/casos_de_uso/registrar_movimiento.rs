use chrono::NaiveDate;
use dominio::{
    catalogo_categorias_base, ErrorDominio, EventoLibro, Monto, MovimientoRegistrado,
    TipoCategoria, TipoMovimiento,
};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::dtos::{formatear_monto, MovimientoDetalleDto, RegistrarMovimientoDto};
use crate::errores::ErrorAplicacion;
use crate::puertos::{GeneradorId, Reloj, RepositorioLibro};

pub struct RegistrarMovimientoCmd {
    pub cuenta_id: String,
    pub tipo_movimiento: String, // "Ingreso" o "Gasto"
    pub monto: Decimal,
    pub moneda: String,
    pub categoria_id: String,
    pub descripcion: String,
    pub fecha: NaiveDate,
}

impl From<RegistrarMovimientoDto> for RegistrarMovimientoCmd {
    fn from(dto: RegistrarMovimientoDto) -> Self {
        Self {
            cuenta_id: dto.cuenta_id,
            tipo_movimiento: dto.tipo_movimiento,
            monto: dto.monto,
            moneda: dto.moneda,
            categoria_id: dto.categoria_id,
            descripcion: dto.descripcion,
            fecha: dto.fecha,
        }
    }
}

/// Caso de uso RegistrarMovimiento (RF-LIB-03 para ingresos, RF-LIB-04 para gastos)
/// Valida la cuenta, moneda, categoría y positividad del monto antes de emitir MovimientoRegistrado.
pub struct RegistrarMovimientoUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> RegistrarMovimientoUseCase<'a, R, C, G> {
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
        cmd: RegistrarMovimientoCmd,
    ) -> Result<MovimientoDetalleDto, ErrorAplicacion> {
        let cuenta_id =
            Uuid::parse_str(&cmd.cuenta_id).map_err(|_| ErrorAplicacion::Validacion {
                campo: "cuenta_id",
                mensaje: "El identificador de la cuenta es inválido".into(),
            })?;

        // Validar que la fecha no sea futura (RF-LIB-03, Entrega 3)
        let hoy = self.reloj.ahora().date_naive();
        if cmd.fecha > hoy {
            return Err(ErrorAplicacion::Validacion {
                campo: "fecha",
                mensaje: "La fecha del movimiento no puede ser futura".into(),
            });
        }

        // 1. Validar tipo de movimiento
        let tipo = match cmd.tipo_movimiento.trim().to_lowercase().as_str() {
            "ingreso" => TipoMovimiento::Ingreso,
            "gasto" => TipoMovimiento::Gasto,
            _ => {
                return Err(ErrorAplicacion::Validacion {
                    campo: "tipo_movimiento",
                    mensaje: "El tipo de movimiento debe ser 'Ingreso' o 'Gasto'".into(),
                })
            }
        };

        // 2. Buscar la cuenta y verificar su moneda
        let eventos = self.repo.listar_eventos()?;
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

        if cuenta.moneda.as_str() != cmd.moneda.trim() {
            return Err(ErrorDominio::MonedasDistintas {
                de: cmd.moneda,
                a: cuenta.moneda.as_str().to_string(),
            }
            .into());
        }

        // 3. Validar que el monto sea estrictamente positivo (RF-LIB-03: "Un monto cero o negativo es rechazado")
        if cmd.monto <= Decimal::ZERO {
            return Err(ErrorAplicacion::Validacion {
                campo: "monto",
                mensaje: "El monto del movimiento debe ser mayor que cero".into(),
            });
        }

        let monto = Monto::nuevo(cmd.monto, cuenta.moneda)?;

        // 4. Validar existencia de la categoría (en catálogo base o personalizadas creadas) y concordancia de tipo
        let mut categoria_info = None;
        for cat in catalogo_categorias_base() {
            if cat.id == cmd.categoria_id.trim()
                || cat
                    .nombre
                    .trim()
                    .eq_ignore_ascii_case(cmd.categoria_id.trim())
            {
                categoria_info = Some((cat.nombre, cat.tipo));
                break;
            }
        }

        if categoria_info.is_none() {
            for evento in &eventos {
                if let EventoLibro::CategoriaCreada(cat) = evento {
                    if cat.id.to_string() == cmd.categoria_id.trim()
                        || cat
                            .nombre
                            .trim()
                            .eq_ignore_ascii_case(cmd.categoria_id.trim())
                    {
                        categoria_info = Some((cat.nombre.clone(), cat.tipo));
                        break;
                    }
                }
            }
        }

        let (categoria_nombre, categoria_tipo) =
            categoria_info.ok_or_else(|| ErrorAplicacion::Validacion {
                campo: "categoria_id",
                mensaje: format!(
                    "La categoría '{}' no existe en el catálogo",
                    cmd.categoria_id
                ),
            })?;

        let tipo_valido = matches!(
            (tipo, categoria_tipo),
            (TipoMovimiento::Ingreso, TipoCategoria::Ingreso)
                | (TipoMovimiento::Gasto, TipoCategoria::Gasto)
        );

        if !tipo_valido {
            return Err(ErrorAplicacion::Validacion {
                campo: "categoria_id",
                mensaje: format!(
                    "No se puede registrar un {} con una categoría de {}",
                    tipo.as_str().to_lowercase(),
                    categoria_tipo.as_str()
                ),
            });
        }

        // 5. Crear el evento inmutable de movimiento
        let movimiento_id = self.generador_id.nuevo_id();
        let timestamp = self.reloj.ahora();
        let descripcion = cmd.descripcion.trim().to_string();

        let evento_mov = MovimientoRegistrado {
            id: movimiento_id,
            cuenta_id,
            tipo,
            monto,
            categoria_id: cmd.categoria_id.trim().to_string(),
            descripcion: descripcion.clone(),
            fecha: cmd.fecha,
            timestamp,
            dispositivo_origen: self.dispositivo.clone(),
        };

        self.repo
            .guardar_evento(&EventoLibro::MovimientoRegistrado(evento_mov))?;

        Ok(MovimientoDetalleDto {
            id: movimiento_id.to_string(),
            cuenta_id: cuenta_id.to_string(),
            tipo: tipo.as_str().into(),
            monto_vigente: monto.cantidad,
            monto_formateado: formatear_monto(monto.cantidad, monto.moneda),
            monto_vigente_formateado: None,
            categoria_id: cmd.categoria_id.trim().to_string(),
            categoria_nombre,
            descripcion,
            fecha: cmd.fecha,
            corregido: false,
            fecha_registro: timestamp.to_rfc3339(),
            movimiento_original_id: None,
            es_de_grupo: false,
            grupo_id: None,
        })
    }
}
