use rust_decimal::Decimal;

use crate::categoria::TipoCategoria;
use crate::errores::ErrorDominio;

/// Umbral de aviso por defecto para presupuestos mensuales (RF-PRE-01).
pub const UMBRAL_PORCENTAJE_POR_DEFECTO: u8 = 80;

/// Valida los parámetros de definición de un presupuesto mensual (RF-PRE-01, RNF-18):
/// - Solo se permiten presupuestos sobre categorías o subcategorías de gasto.
/// - El límite debe ser estrictamente positivo (`> 0`).
/// - El umbral de aviso debe estar en el rango `1..=99`.
pub fn validar_parametros_presupuesto(
    monto_limite: Decimal,
    umbral_porcentaje: u8,
    tipo_categoria: TipoCategoria,
) -> Result<(), ErrorDominio> {
    if tipo_categoria != TipoCategoria::Gasto {
        return Err(ErrorDominio::PresupuestoEnCategoriaIngreso);
    }
    if monto_limite <= Decimal::ZERO {
        return Err(ErrorDominio::PresupuestoLimiteInvalido);
    }
    if !(1..=99).contains(&umbral_porcentaje) {
        return Err(ErrorDominio::PresupuestoUmbralInvalido);
    }
    Ok(())
}

/// Valida el formato `"YYYY-MM"` de un año-mes de presupuesto.
pub fn validar_anio_mes(anio_mes: &str) -> Result<(), ErrorDominio> {
    let bytes = anio_mes.as_bytes();
    if bytes.len() != 7 || bytes[4] != b'-' {
        return Err(ErrorDominio::FechaInvalida {
            campo: "anio_mes",
            mensaje: "El mes del presupuesto debe tener formato YYYY-MM.".to_string(),
        });
    }
    let anio: u32 = anio_mes[0..4]
        .parse()
        .map_err(|_| ErrorDominio::FechaInvalida {
            campo: "anio_mes",
            mensaje: "El año del presupuesto no es válido.".to_string(),
        })?;
    let mes: u32 = anio_mes[5..7]
        .parse()
        .map_err(|_| ErrorDominio::FechaInvalida {
            campo: "anio_mes",
            mensaje: "El mes del presupuesto no es válido.".to_string(),
        })?;

    if anio == 0 || !(1..=12).contains(&mes) {
        return Err(ErrorDominio::FechaInvalida {
            campo: "anio_mes",
            mensaje: "El mes del presupuesto debe estar entre 01 y 12.".to_string(),
        });
    }
    Ok(())
}
