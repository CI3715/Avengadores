use std::collections::{BTreeMap, HashMap};

use chrono::NaiveDate;
use dominio::{
    ordenar_eventos_canonicamente, ErrorDominio, EventoLibro, Monto, TasaRegistrada, TipoMovimiento,
};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::{
    errores::{validacion, ErrorAplicacion},
    soporte_entrega4::tasa_vigente,
};

#[derive(Debug, Clone)]
pub(crate) struct GastoParaInforme {
    pub cuenta_id: Uuid,
    pub categoria_id: String,
    pub monto: Monto,
    pub fecha: NaiveDate,
}

struct MovimientoVigente {
    gasto: GastoParaInforme,
    tipo: TipoMovimiento,
    es_de_grupo: bool,
}

/// Reconstruye cada movimiento una sola vez con sus datos corregidos.
pub(crate) fn proyectar_gastos(
    eventos: &[EventoLibro],
) -> Result<Vec<GastoParaInforme>, ErrorAplicacion> {
    let mut unicos = HashMap::new();

    for evento in eventos {
        if let Some(anterior) = unicos.insert(evento.id(), evento.clone()) {
            if anterior != *evento {
                return Err(validacion(
                    "evento",
                    "Hay eventos con el mismo identificador y datos diferentes.",
                ));
            }
        }
    }

    let mut ordenados: Vec<_> = unicos.into_values().collect();
    ordenar_eventos_canonicamente(&mut ordenados);
    let mut movimientos = BTreeMap::new();

    // Primero reúne los originales, incluso si una corrección llegó antes.
    for evento in &ordenados {
        match evento {
            EventoLibro::MovimientoRegistrado(movimiento) => {
                movimientos.insert(
                    movimiento.id,
                    MovimientoVigente {
                        gasto: GastoParaInforme {
                            cuenta_id: movimiento.cuenta_id,
                            categoria_id: movimiento.categoria_id.clone(),
                            monto: movimiento.monto,
                            fecha: movimiento.fecha,
                        },
                        tipo: movimiento.tipo,
                        es_de_grupo: false,
                    },
                );
            }
            EventoLibro::GastoDeGrupoAplicado(cuota) => {
                movimientos.insert(
                    cuota.id,
                    MovimientoVigente {
                        gasto: GastoParaInforme {
                            cuenta_id: cuota.cuenta_id,
                            categoria_id: cuota.categoria_efectiva().to_string(),
                            monto: cuota.monto,
                            fecha: cuota.fecha,
                        },
                        tipo: TipoMovimiento::Gasto,
                        es_de_grupo: true,
                    },
                );
            }
            _ => {}
        }
    }

    // El monto vigente ya incorpora el ajuste. No se suma otra vez el delta.
    for evento in &ordenados {
        if let EventoLibro::MovimientoCorregido(correccion) = evento {
            let movimiento = movimientos
                .get_mut(&correccion.movimiento_original_id)
                .ok_or_else(|| {
                    validacion(
                        "movimiento",
                        "La corrección no tiene un movimiento original.",
                    )
                })?;

            if movimiento.es_de_grupo {
                return Err(ErrorDominio::MovimientoDeGrupoNoEditable.into());
            }

            if movimiento.gasto.cuenta_id != correccion.cuenta_id
                || movimiento.gasto.monto.moneda != correccion.nuevo_monto_vigente.moneda
                || movimiento.gasto.monto.moneda != correccion.monto_ajuste.moneda
            {
                return Err(validacion(
                    "movimiento",
                    "La corrección no corresponde a la cuenta o moneda original.",
                ));
            }

            if correccion.nuevo_monto_vigente.cantidad < Decimal::ZERO {
                return Err(validacion(
                    "monto",
                    "El monto corregido no puede ser negativo.",
                ));
            }

            movimiento.gasto.monto = correccion.nuevo_monto_vigente;

            if let Some(categoria) = &correccion.nueva_categoria_id {
                movimiento.gasto.categoria_id = categoria.clone();
            }
            if let Some(fecha) = correccion.nueva_fecha {
                movimiento.gasto.fecha = fecha;
            }
        }
    }

    Ok(movimientos
        .into_values()
        .filter(|movimiento| movimiento.tipo == TipoMovimiento::Gasto)
        .map(|movimiento| movimiento.gasto)
        .collect())
}

/// Valora el gasto a su fecha económica, sin redondear resultados intermedios.
pub(crate) fn valorar_gasto(
    gasto: &GastoParaInforme,
    moneda_destino: &str,
    tasas: &[TasaRegistrada],
) -> Result<Decimal, ErrorAplicacion> {
    let cantidad = gasto.monto.cantidad;
    let origen = gasto.monto.moneda.as_str();

    if cantidad < Decimal::ZERO {
        return Err(validacion(
            "monto",
            "El gasto no puede tener un monto negativo.",
        ));
    }

    if origen == moneda_destino || cantidad == Decimal::ZERO {
        return Ok(cantidad);
    }

    let (tasa, inversa) = tasa_vigente(tasas.to_vec(), origen, moneda_destino, gasto.fecha)
        .ok_or_else(|| ErrorDominio::TasaFaltante {
            origen: origen.to_string(),
            destino: moneda_destino.to_string(),
            fecha: gasto.fecha,
        })?;

    let convertido = if inversa {
        cantidad.checked_div(tasa.valor)
    } else {
        cantidad.checked_mul(tasa.valor)
    };

    convertido
        .ok_or_else(|| validacion("monto", "La conversión del gasto excede el rango decimal."))
}
