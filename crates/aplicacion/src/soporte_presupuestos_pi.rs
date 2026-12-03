// Funciones cocreadas con pi del laboratorio para la Entrega 9.
// Revisión local: sin macros adicionales, operaciones checked
// y redondeo del porcentaje a cero decimales solo para mostrar.

use rust_decimal::{prelude::ToPrimitive, Decimal, RoundingStrategy};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EstadoPresupuesto {
    EnOrden,
    CercaDelLimite,
    Excedido { monto_excedido: Decimal },
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AvisoPresupuesto {
    CercaDelLimite,
    Excedido { monto_excedido: Decimal },
}

pub fn clasificar_estado_presupuesto(
    gastado: Decimal,
    limite: Decimal,
    umbral_pct: u8,
) -> Result<EstadoPresupuesto, String> {
    if limite <= Decimal::ZERO {
        return Err("El límite debe ser mayor que cero".to_string());
    }

    if !(1..=99).contains(&umbral_pct) {
        return Err("El umbral debe estar entre 1 y 99".to_string());
    }

    if gastado > limite {
        let monto_excedido = gastado
            .checked_sub(limite)
            .ok_or("Desbordamiento al calcular el monto excedido")?;
        return Ok(EstadoPresupuesto::Excedido { monto_excedido });
    }

    if gastado <= Decimal::ZERO {
        return Ok(EstadoPresupuesto::EnOrden);
    }

    let gastado_por_cien = gastado
        .checked_mul(Decimal::from(100))
        .ok_or("Desbordamiento al calcular el gasto porcentual")?;
    let limite_por_umbral = limite
        .checked_mul(Decimal::from(umbral_pct))
        .ok_or("Desbordamiento al calcular el umbral")?;

    if gastado_por_cien >= limite_por_umbral {
        Ok(EstadoPresupuesto::CercaDelLimite)
    } else {
        Ok(EstadoPresupuesto::EnOrden)
    }
}

pub fn detectar_cruce_presupuesto(
    estado_antes: &EstadoPresupuesto,
    estado_despues: &EstadoPresupuesto,
) -> Option<AvisoPresupuesto> {
    match (estado_antes, estado_despues) {
        (EstadoPresupuesto::EnOrden, EstadoPresupuesto::CercaDelLimite) => {
            Some(AvisoPresupuesto::CercaDelLimite)
        }
        (
            EstadoPresupuesto::EnOrden | EstadoPresupuesto::CercaDelLimite,
            EstadoPresupuesto::Excedido { monto_excedido },
        ) => Some(AvisoPresupuesto::Excedido {
            monto_excedido: *monto_excedido,
        }),
        _ => None,
    }
}

pub fn calcular_porcentaje_redondeado(gastado: Decimal, limite: Decimal) -> u32 {
    if limite <= Decimal::ZERO || gastado <= Decimal::ZERO {
        return 0;
    }

    let Some(multiplicacion) = gastado.checked_mul(Decimal::from(100)) else {
        return u32::MAX;
    };

    let Some(division) = multiplicacion.checked_div(limite) else {
        return u32::MAX;
    };

    division
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
        .to_u32()
        .unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clasifica_antes_del_umbral_en_el_umbral_y_en_el_limite() {
        for (gastado, esperado) in [
            (79, EstadoPresupuesto::EnOrden),
            (80, EstadoPresupuesto::CercaDelLimite),
            (100, EstadoPresupuesto::CercaDelLimite),
            (-10, EstadoPresupuesto::EnOrden),
        ] {
            assert_eq!(
                clasificar_estado_presupuesto(Decimal::from(gastado), Decimal::from(100), 80,),
                Ok(esperado),
            );
        }
    }

    #[test]
    fn calcula_excedido_exacto() {
        assert_eq!(
            clasificar_estado_presupuesto(Decimal::from(60610), Decimal::from(60000), 80,),
            Ok(EstadoPresupuesto::Excedido {
                monto_excedido: Decimal::from(610),
            }),
        );
    }

    #[test]
    fn rechaza_parametros_invalidos() {
        for limite in [0, -10] {
            assert!(
                clasificar_estado_presupuesto(Decimal::from(50), Decimal::from(limite), 80,)
                    .is_err()
            );
        }

        for umbral in [0, 100] {
            assert!(
                clasificar_estado_presupuesto(Decimal::from(50), Decimal::from(100), umbral,)
                    .is_err()
            );
        }
    }

    #[test]
    fn clasificacion_devuelve_error_ante_desbordamiento() {
        assert!(clasificar_estado_presupuesto(Decimal::MAX, Decimal::MAX, 80,).is_err());
    }

    #[test]
    fn avisa_solo_en_transiciones_ascendentes() {
        let estados = [
            EstadoPresupuesto::EnOrden,
            EstadoPresupuesto::CercaDelLimite,
            EstadoPresupuesto::Excedido {
                monto_excedido: Decimal::from(100),
            },
        ];

        for (i, antes) in estados.iter().enumerate() {
            for (j, despues) in estados.iter().enumerate() {
                let esperado = if j > i {
                    match despues {
                        EstadoPresupuesto::CercaDelLimite => Some(AvisoPresupuesto::CercaDelLimite),
                        EstadoPresupuesto::Excedido { monto_excedido } => {
                            Some(AvisoPresupuesto::Excedido {
                                monto_excedido: *monto_excedido,
                            })
                        }
                        EstadoPresupuesto::EnOrden => None,
                    }
                } else {
                    None
                };

                assert_eq!(detectar_cruce_presupuesto(antes, despues), esperado,);
            }
        }

        assert_eq!(
            detectar_cruce_presupuesto(
                &estados[2],
                &EstadoPresupuesto::Excedido {
                    monto_excedido: Decimal::from(150),
                },
            ),
            None,
        );
    }

    #[test]
    fn permite_avisar_al_volver_a_cruzar() {
        let cerca = EstadoPresupuesto::CercaDelLimite;
        let orden = EstadoPresupuesto::EnOrden;

        assert_eq!(detectar_cruce_presupuesto(&cerca, &orden), None);
        assert_eq!(
            detectar_cruce_presupuesto(&orden, &cerca),
            Some(AvisoPresupuesto::CercaDelLimite),
        );
    }

    #[test]
    fn porcentaje_se_redondea_solo_para_mostrar() {
        for (gastado, limite, esperado) in [
            (0, 100, 0),
            (80, 100, 80),
            (101, 100, 101),
            (1, 8, 13),
            (1, 3, 33),
            (50, 0, 0),
            (50, -10, 0),
            (-10, 100, 0),
        ] {
            assert_eq!(
                calcular_porcentaje_redondeado(Decimal::from(gastado), Decimal::from(limite),),
                esperado,
            );
        }
    }

    #[test]
    fn porcentaje_satura_si_supera_el_rango() {
        assert_eq!(
            calcular_porcentaje_redondeado(Decimal::MAX, Decimal::ONE),
            u32::MAX,
        );
        assert_eq!(
            calcular_porcentaje_redondeado(
                Decimal::from(u32::MAX) + Decimal::ONE,
                Decimal::from(100),
            ),
            u32::MAX,
        );
    }
}
