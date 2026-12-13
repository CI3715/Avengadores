use dominio::cuenta::calcular_composicion_cuenta;
use dominio::EventoLibro;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

use crate::dtos::{formatear_monto, DetalleCuentaDto, MovimientoDetalleDto};
use crate::errores::ErrorAplicacion;
use crate::puertos::RepositorioLibro;

/// Caso de uso ObtenerDetalleCuenta (RF-LIB-09, INV-05, INV-18)
/// Proyecta el estado de una cuenta: calcula su composición contable exacta (saldo inicial,
/// ingresos, gastos, ajustes y saldo actual) y reconstruye el desglose completo de movimientos y ajustes vigentes.
pub struct ObtenerDetalleCuentaUseCase<'a, R: RepositorioLibro> {
    pub repo: &'a R,
}

impl<'a, R: RepositorioLibro> ObtenerDetalleCuentaUseCase<'a, R> {
    pub fn nuevo(repo: &'a R) -> Self {
        Self { repo }
    }

    pub fn ejecutar(&self, cuenta_id_str: &str) -> Result<DetalleCuentaDto, ErrorAplicacion> {
        let cuenta_id =
            Uuid::parse_str(cuenta_id_str.trim()).map_err(|_| ErrorAplicacion::Validacion {
                campo: "cuenta_id",
                mensaje: "El identificador de la cuenta es inválido".into(),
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

        // 2. Ordenar eventos canónicamente y mapear catálogo vigente (incluye renombres)
        let mut eventos = eventos;
        dominio::ordenar_eventos_canonicamente(&mut eventos);
        let mut nombres_categorias: HashMap<String, String> = HashMap::new();
        for cat in crate::proyeccion_e9::proyectar_categorias(&eventos) {
            nombres_categorias.insert(cat.id.clone(), cat.nombre.clone());
            nombres_categorias.insert(cat.nombre.to_lowercase(), cat.nombre);
        }

        // 3. Proyectar composición matemática oficial del saldo (INV-05, INV-18, INV-13)
        let composicion = calcular_composicion_cuenta(
            cuenta.cuenta_id,
            cuenta.saldo_inicial,
            cuenta.moneda,
            &eventos,
        )?;

        // 4. Proyectar movimientos y ajustes respetando idempotencia (INV-13)
        let mut movimientos_map: HashMap<Uuid, MovimientoDetalleDto> = HashMap::new();
        let mut ajustes_vec: Vec<MovimientoDetalleDto> = Vec::new();
        let mut eventos_procesados = HashSet::new();

        for evento in &eventos {
            if !eventos_procesados.insert(evento.id()) {
                continue;
            }

            match evento {
                EventoLibro::MovimientoRegistrado(m) if m.cuenta_id == cuenta_id => {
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
                        monto_vigente_formateado: None,
                        categoria_id: m.categoria_id.clone(),
                        categoria_nombre: cat_nombre,
                        descripcion: m.descripcion.clone(),
                        fecha: m.fecha,
                        corregido: false,
                        fecha_registro: m.timestamp.to_rfc3339(),
                        movimiento_original_id: None,
                        es_de_grupo: false,
                        avisos_presupuesto: Vec::new(),
                        advertencia_presupuesto: None,
                        grupo_id: None,
                    };

                    movimientos_map.insert(m.id, dto);
                }
                EventoLibro::GastoDeGrupoAplicado(gasto) if gasto.cuenta_id == cuenta_id => {
                    let cat_id = gasto.categoria_efectiva().to_string();
                    let cat_nombre = nombres_categorias
                        .get(&cat_id)
                        .cloned()
                        .unwrap_or_else(|| "Otros gastos".to_string());
                    let dto = MovimientoDetalleDto {
                        id: gasto.id.to_string(),
                        cuenta_id: gasto.cuenta_id.to_string(),
                        tipo: "Gasto".to_string(),
                        monto_vigente: gasto.monto.cantidad,
                        monto_formateado: formatear_monto(gasto.monto.cantidad, gasto.monto.moneda),
                        monto_vigente_formateado: None,
                        categoria_id: cat_id,
                        categoria_nombre: cat_nombre,
                        descripcion: gasto.descripcion.clone(),
                        fecha: gasto.fecha,
                        corregido: false,
                        fecha_registro: gasto.timestamp.to_rfc3339(),
                        movimiento_original_id: None,
                        es_de_grupo: true,
                        avisos_presupuesto: Vec::new(),
                        advertencia_presupuesto: None,
                        grupo_id: Some(gasto.grupo_id.clone()),
                    };

                    movimientos_map.insert(gasto.id, dto);
                }
                EventoLibro::MovimientoCorregido(c) if c.cuenta_id == cuenta_id => {
                    let mut cat_nombre_ajuste = "Movimiento".to_string();
                    let mut fecha_ajuste = c.timestamp.date_naive();

                    if let Some(mov) = movimientos_map.get_mut(&c.movimiento_original_id) {
                        mov.corregido = true;
                        mov.monto_vigente = c.nuevo_monto_vigente.cantidad;
                        mov.monto_vigente_formateado = Some(formatear_monto(
                            c.nuevo_monto_vigente.cantidad,
                            c.nuevo_monto_vigente.moneda,
                        ));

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

                        cat_nombre_ajuste = mov.categoria_nombre.clone();
                        fecha_ajuste = mov.fecha;
                    }

                    // Fila de ajuste correspondiente en el historial
                    let ajuste_dto = MovimientoDetalleDto {
                        id: c.id.to_string(),
                        cuenta_id: c.cuenta_id.to_string(),
                        tipo: "Ajuste".to_string(),
                        monto_vigente: c.monto_ajuste.cantidad,
                        monto_formateado: formatear_monto(
                            c.monto_ajuste.cantidad.abs(),
                            c.monto_ajuste.moneda,
                        ),
                        monto_vigente_formateado: None,
                        categoria_id: "ajuste".to_string(),
                        categoria_nombre: format!("Ajuste a {}", cat_nombre_ajuste),
                        descripcion: format!(
                            "Monto correcto: {}",
                            formatear_monto(
                                c.nuevo_monto_vigente.cantidad,
                                c.nuevo_monto_vigente.moneda
                            )
                        ),
                        fecha: c.nueva_fecha.unwrap_or(fecha_ajuste),
                        corregido: false,
                        fecha_registro: c.timestamp.to_rfc3339(),
                        movimiento_original_id: Some(c.movimiento_original_id.to_string()),
                        es_de_grupo: false,
                        avisos_presupuesto: Vec::new(),
                        advertencia_presupuesto: None,
                        grupo_id: None,
                    };

                    ajustes_vec.push(ajuste_dto);
                }
                _ => {}
            }
        }

        // Combinar movimientos originales y ajustes
        let mut movimientos: Vec<MovimientoDetalleDto> = movimientos_map.into_values().collect();
        movimientos.extend(ajustes_vec);

        // 5. Ordenar movimientos por fecha contable descendente y timestamp UTC descendente
        movimientos.sort_by(|a, b| {
            let ts_a = chrono::DateTime::parse_from_rfc3339(&a.fecha_registro).ok();
            let ts_b = chrono::DateTime::parse_from_rfc3339(&b.fecha_registro).ok();
            b.fecha
                .cmp(&a.fecha)
                .then_with(|| ts_b.cmp(&ts_a))
                .then_with(|| b.id.cmp(&a.id))
        });

        let fecha_creacion = cuenta.fecha_alta_contable();
        Ok(DetalleCuentaDto {
            cuenta_id: cuenta.cuenta_id.to_string(),
            nombre: cuenta.nombre,
            tipo: cuenta.tipo.as_str().into(),
            moneda: cuenta.moneda.as_str().into(),
            simbolo_moneda: cuenta.moneda.simbolo().into(),
            saldo_inicial: composicion.saldo_inicial,
            saldo_inicial_formateado: formatear_monto(composicion.saldo_inicial, cuenta.moneda),
            fecha_creacion,
            total_ingresos: composicion.total_ingresos,
            total_ingresos_formateado: formatear_monto(composicion.total_ingresos, cuenta.moneda),
            total_gastos: composicion.total_gastos,
            total_gastos_formateado: formatear_monto(composicion.total_gastos, cuenta.moneda),
            total_ajustes: composicion.total_ajustes,
            total_ajustes_formateado: formatear_monto(composicion.total_ajustes, cuenta.moneda),
            saldo_actual: composicion.saldo_actual,
            saldo_actual_formateado: formatear_monto(composicion.saldo_actual, cuenta.moneda),
            movimientos,
        })
    }
}
