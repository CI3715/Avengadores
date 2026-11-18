use std::collections::{BTreeMap, HashMap};

use chrono::NaiveDate;
use dominio::{Cuenta, EventoLibro, Monto, TipoMovimiento};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::{dtos::MonedaDto, errores::validacion, puertos::RepositorioLibro, ErrorAplicacion};

fn error(mensaje: &str) -> ErrorAplicacion {
    validacion("saldo", mensaje)
}

// Proyección de lectura por fecha económica.
// Utiliza las correcciones actualmente conocidas.
pub(crate) fn saldos_cuentas_a_fecha(
    eventos: &[EventoLibro],
    fecha: NaiveDate,
) -> Result<Vec<(Cuenta, Decimal)>, ErrorAplicacion> {
    let mut vistos = HashMap::new();
    let mut cuentas = BTreeMap::new();

    let mut movimientos: HashMap<Uuid, (Uuid, TipoMovimiento, Monto, NaiveDate)> = HashMap::new();

    for evento in eventos {
        if let Some(previo) = vistos.insert(evento.id(), evento) {
            if previo != evento {
                return Err(error("Hay eventos con el mismo ID y datos distintos"));
            }

            continue;
        }

        match evento {
            EventoLibro::CuentaCreada(e) => {
                if e.timestamp.date_naive() <= fecha {
                    if cuentas.contains_key(&e.cuenta_id) {
                        return Err(error("Cuenta creada más de una vez"));
                    }

                    Monto::nuevo(e.saldo_inicial, e.moneda)?;

                    let cuenta = Cuenta::nueva(
                        e.cuenta_id,
                        e.nombre.clone(),
                        e.tipo,
                        e.moneda,
                        e.saldo_inicial,
                    )?;

                    cuentas.insert(e.cuenta_id, cuenta);
                }
            }

            EventoLibro::MovimientoRegistrado(e) => {
                movimientos.insert(e.id, (e.cuenta_id, e.tipo, e.monto, e.fecha));
            }

            EventoLibro::GastoDeGrupoAplicado(e) => {
                movimientos.insert(
                    e.id,
                    (e.cuenta_id, TipoMovimiento::Gasto, e.monto, e.fecha),
                );
            }

            EventoLibro::MovimientoCorregido(e) => {
                let movimiento = movimientos
                    .get_mut(&e.movimiento_original_id)
                    .ok_or_else(|| error("Corrección sin movimiento original"))?;

                if movimiento.0 != e.cuenta_id
                    || movimiento.2.moneda != e.nuevo_monto_vigente.moneda
                    || movimiento.2.moneda != e.monto_ajuste.moneda
                {
                    return Err(error(
                        "La corrección no coincide con la cuenta o moneda original",
                    ));
                }

                let diferencia = e
                    .nuevo_monto_vigente
                    .cantidad
                    .checked_sub(movimiento.2.cantidad)
                    .ok_or_else(|| error("Ajuste fuera de rango"))?;

                let esperado = if movimiento.1 == TipoMovimiento::Ingreso {
                    diferencia
                } else {
                    -diferencia
                };

                if esperado != e.monto_ajuste.cantidad {
                    return Err(error("Delta de corrección inconsistente"));
                }

                movimiento.2 = e.nuevo_monto_vigente;

                if let Some(nueva_fecha) = e.nueva_fecha {
                    movimiento.3 = nueva_fecha;
                }
            }

            _ => {}
        }
    }

    for (cuenta_id, tipo, monto, dia) in movimientos.into_values() {
        if dia > fecha {
            continue;
        }

        if let Some(cuenta) = cuentas.get_mut(&cuenta_id) {
            if cuenta.moneda != monto.moneda {
                return Err(error("Moneda del movimiento incompatible con la cuenta"));
            }

            Monto::nuevo(monto.cantidad, cuenta.moneda)?;

            if monto.cantidad < Decimal::ZERO {
                return Err(error("El monto vigente no puede ser negativo"));
            }

            let cantidad = if tipo == TipoMovimiento::Ingreso {
                monto.cantidad
            } else {
                -monto.cantidad
            };

            cuenta.saldo_actual = cuenta
                .saldo_actual
                .checked_add(cantidad)
                .ok_or_else(|| error("Saldo fuera del rango decimal"))?;
        }
    }

    Ok(cuentas
        .into_values()
        .map(|cuenta| {
            let saldo = cuenta.saldo_actual;
            (cuenta, saldo)
        })
        .collect())
}

pub(crate) fn catalogo<R: RepositorioLibro>(repo: &R) -> Result<Vec<MonedaDto>, ErrorAplicacion> {
    let mut monedas: Vec<_> = dominio::catalogo_base()
        .into_iter()
        .map(|moneda| MonedaDto {
            codigo: moneda.codigo.as_str().into(),
            nombre: moneda.nombre,
            simbolo: moneda.simbolo,
            decimales: moneda.decimales,
            es_de_fabrica: true,
        })
        .collect();

    for moneda in repo.listar_monedas_personalizadas()? {
        if monedas.iter().any(|m| m.codigo == moneda.codigo) {
            return Err(validacion(
                "codigo",
                "Código de moneda repetido en el libro",
            ));
        }

        monedas.push(MonedaDto {
            codigo: moneda.codigo,
            nombre: moneda.nombre,
            simbolo: moneda.simbolo,
            decimales: moneda.decimales,
            es_de_fabrica: false,
        });
    }

    Ok(monedas)
}

pub(crate) fn formatear(cantidad: Decimal, simbolo: &str, decimales: u8) -> String {
    let texto = format!("{:.*}", usize::from(decimales), cantidad);
    let (entero, fraccion) = texto.split_once('.').unwrap_or((&texto, ""));

    let negativo = entero.starts_with('-');
    let entero = entero.trim_start_matches('-');
    let mut agrupado = String::new();

    for (indice, caracter) in entero.chars().enumerate() {
        if indice > 0 && (entero.len() - indice) % 3 == 0 {
            agrupado.push('.');
        }

        agrupado.push(caracter);
    }

    let parte_decimal = if decimales == 0 {
        String::new()
    } else {
        format!(",{}", fraccion)
    };

    format!(
        "{} {}{}{}",
        simbolo,
        if negativo { "-" } else { "" },
        agrupado,
        parte_decimal
    )
}

pub(crate) fn tasa_vigente(
    mut tasas: Vec<dominio::TasaRegistrada>,
    origen: &str,
    destino: &str,
    fecha: NaiveDate,
) -> Option<(dominio::TasaRegistrada, bool)> {
    tasas.sort_by(|a, b| {
        b.fecha
            .cmp(&a.fecha)
            .then(b.timestamp.cmp(&a.timestamp))
            .then(b.id.cmp(&a.id))
    });

    for inversa in [false, true] {
        let tasa = tasas.iter().find(|t| {
            t.fecha <= fecha
                && t.valor > Decimal::ZERO
                && if inversa {
                    t.moneda_origen == destino && t.moneda_destino == origen
                } else {
                    t.moneda_origen == origen && t.moneda_destino == destino
                }
        });

        if let Some(tasa) = tasa {
            return Some((tasa.clone(), inversa));
        }
    }

    None
}

pub(crate) fn formatear_decimal(cantidad: Decimal) -> String {
    let texto = cantidad.to_string();
    let (entero, fraccion) = texto.split_once('.').unwrap_or((&texto, ""));

    let negativo = entero.starts_with('-');
    let entero = entero.trim_start_matches('-');
    let mut agrupado = String::new();

    for (indice, caracter) in entero.chars().enumerate() {
        if indice > 0 && (entero.len() - indice) % 3 == 0 {
            agrupado.push('.');
        }

        agrupado.push(caracter);
    }

    let parte_decimal = if fraccion.is_empty() {
        String::new()
    } else {
        format!(",{}", fraccion)
    };

    format!(
        "{}{}{}",
        if negativo { "-" } else { "" },
        agrupado,
        parte_decimal
    )
}
