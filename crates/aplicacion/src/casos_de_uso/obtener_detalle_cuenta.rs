use std::collections::{HashMap, HashSet};
use dominio::{catalogo_categorias_base, EventoLibro, TipoMovimiento};
use uuid::Uuid;

use crate::dtos::{formatear_monto, DetalleCuentaDto, MovimientoDetalleDto};
use crate::errores::ErrorAplicacion;
use crate::puertos::RepositorioLibro;

/// Caso de uso ObtenerDetalleCuenta (RF-LIB-09, INV-05)
/// Proyecta el estado de una cuenta: calcula su saldo exacto y reconstruye el desglose de movimientos vigentes.
pub struct ObtenerDetalleCuentaUseCase<'a, R: RepositorioLibro> {
    pub repo: &'a R,
}

impl<'a, R: RepositorioLibro> ObtenerDetalleCuentaUseCase<'a, R> {
    pub fn nuevo(repo: &'a R) -> Self {
        Self { repo }
    }

    pub fn ejecutar(&self, cuenta_id_str: &str) -> Result<DetalleCuentaDto, ErrorAplicacion> {
        let cuenta_id = Uuid::parse_str(cuenta_id_str.trim()).map_err(|_| {
            ErrorAplicacion::Validacion {
                campo: "cuenta_id",
                mensaje: "El identificador de la cuenta es inválido".into(),
            }
        })?;

        let eventos = self.repo.listar_eventos()?;

        // 1. Encontrar la creación de la cuenta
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

        // 2. Mapear catálogo de nombres de categorías (base + creadas)
        let mut nombres_categorias: HashMap<String, String> = HashMap::new();
        for cat in catalogo_categorias_base() {
            nombres_categorias.insert(cat.id, cat.nombre);
        }
        for evento in &eventos {
            if let EventoLibro::CategoriaCreada(cat) = evento {
                nombres_categorias.insert(cat.id.to_string(), cat.nombre.clone());
                nombres_categorias.insert(cat.nombre.to_lowercase(), cat.nombre.clone());
            }
        }

        // 3. Proyectar saldo y movimientos respetando idempotencia (INV-13)
        let mut saldo_acumulado = cuenta.saldo_inicial;
        let mut movimientos_map: HashMap<Uuid, MovimientoDetalleDto> = HashMap::new();
        let mut orden_insercion: Vec<Uuid> = Vec::new();
        let mut eventos_procesados = HashSet::new();

        for evento in &eventos {
            if !eventos_procesados.insert(evento.id()) {
                continue;
            }

            match evento {
                EventoLibro::MovimientoRegistrado(m) if m.cuenta_id == cuenta_id => {
                    match m.tipo {
                        TipoMovimiento::Ingreso => saldo_acumulado += m.monto.cantidad,
                        TipoMovimiento::Gasto => saldo_acumulado -= m.monto.cantidad,
                    }

                    let cat_nombre = nombres_categorias
                        .get(&m.categoria_id)
                        .cloned()
                        .unwrap_or_else(|| m.categoria_id.clone());

                    let dto = MovimientoDetalleDto {
                        id: m.id.to_string(),
                        cuenta_id: m.cuenta_id.to_string(),
                        tipo: m.tipo.as_str().into(),
                        monto_vigente: m.monto.cantidad,
                        monto_formateado: formatear_monto(m.monto.cantidad, m.monto.moneda),
                        categoria_id: m.categoria_id.clone(),
                        categoria_nombre: cat_nombre,
                        descripcion: m.descripcion.clone(),
                        fecha: m.fecha,
                        corregido: false,
                        fecha_registro: m.timestamp.to_rfc3339(),
                    };

                    movimientos_map.insert(m.id, dto);
                    orden_insercion.push(m.id);
                }
                EventoLibro::MovimientoCorregido(c) if c.cuenta_id == cuenta_id => {
                    // INV-05: El saldo suma directamente el ajuste delta
                    saldo_acumulado += c.monto_ajuste.cantidad;

                    if let Some(mov) = movimientos_map.get_mut(&c.movimiento_original_id) {
                        mov.corregido = true;
                        mov.monto_vigente = c.nuevo_monto_vigente.cantidad;
                        mov.monto_formateado = formatear_monto(
                            c.nuevo_monto_vigente.cantidad,
                            c.nuevo_monto_vigente.moneda,
                        );

                        if let Some(nueva_cat) = &c.nueva_categoria_id {
                            mov.categoria_id = nueva_cat.clone();
                            mov.categoria_nombre = nombres_categorias
                                .get(nueva_cat)
                                .cloned()
                                .unwrap_or_else(|| nueva_cat.clone());
                        }

                        if let Some(nueva_desc) = &c.nueva_descripcion {
                            mov.descripcion = nueva_desc.clone();
                        }

                        if let Some(nueva_fec) = c.nueva_fecha {
                            mov.fecha = nueva_fec;
                        }
                    }
                }
                _ => {}
            }
        }

        // 4. Ordenar movimientos por fecha contable descendente (y orden de registro como desempate)
        let mut movimientos: Vec<MovimientoDetalleDto> = movimientos_map.into_values().collect();
        movimientos.sort_by(|a, b| b.fecha.cmp(&a.fecha).then(b.fecha_registro.cmp(&a.fecha_registro)));

        Ok(DetalleCuentaDto {
            cuenta_id: cuenta.cuenta_id.to_string(),
            nombre: cuenta.nombre,
            tipo: cuenta.tipo.as_str().into(),
            moneda: cuenta.moneda.as_str().into(),
            simbolo_moneda: cuenta.moneda.simbolo().into(),
            saldo_actual: saldo_acumulado,
            saldo_actual_formateado: formatear_monto(saldo_acumulado, cuenta.moneda),
            movimientos,
        })
    }
}
