use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Participante de entrada para registrar o dividir un gasto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParticipanteGastoInput {
    pub usuario_id: String,
    #[serde(default)]
    pub username: String,
    pub valor: Option<Decimal>,
}

/// Representa la cuota final calculada para un participante de un gasto compartido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CuotaParticipante {
    pub usuario_id: String,
    pub username: String,
    pub monto: Decimal,
    pub porcentaje: Option<Decimal>,
    pub incluye_redondeo: bool,
}

/// Reglas de división soportadas (RF-COM-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReglaDivision {
    PartesIguales,
    Porcentajes,
    MontosFijos,
}

/// Balance individual de un miembro en el grupo (RF-COM-08).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BalanceMiembro {
    pub usuario_id: String,
    pub username: String,
    pub pagado: Decimal,
    pub le_corresponde: Decimal,
    pub balance: Decimal,
}

/// Formatea un porcentaje en español: sin decimales innecesarios si es entero,
/// o con coma decimal si tiene parte fraccionaria (RF-COM-05, RNF-20).
fn formatear_porcentaje_es(val: Decimal) -> String {
    if val.fract() == Decimal::ZERO {
        format!("{}", val.trunc())
    } else {
        format!("{:.2}", val).replace('.', ",")
    }
}

/// Formatea un monto monetario en español: siempre con 2 decimales y coma decimal (RNF-20).
fn formatear_monto_es(val: Decimal) -> String {
    format!("{:.2}", val).replace('.', ",")
}

/// Valida que una lista de porcentajes sume exactamente 100 (RF-COM-05).
/// Generada mediante IA pi del laboratorio para Entrega 6.
pub fn validar_porcentajes_division(porcentajes: &[Decimal]) -> Result<(), String> {
    if porcentajes.is_empty() {
        return Err("Debe haber al menos un participante".to_string());
    }

    let mut suma = Decimal::ZERO;

    for &porcentaje in porcentajes {
        if porcentaje <= Decimal::ZERO {
            return Err("Los porcentajes deben ser mayores a cero".to_string());
        }

        if porcentaje.normalize().scale() > 2 {
            return Err("Los porcentajes no pueden tener más de dos decimales".to_string());
        }

        suma = suma
            .checked_add(porcentaje)
            .ok_or("La suma de porcentajes excede el rango permitido")?;
    }

    if suma == Decimal::from(100) {
        Ok(())
    } else if suma < Decimal::from(100) {
        let falta = Decimal::from(100) - suma;
        Err(format!(
            "Los porcentajes suman {}; faltan {}",
            formatear_porcentaje_es(suma),
            formatear_porcentaje_es(falta)
        ))
    } else {
        let sobra = suma - Decimal::from(100);
        Err(format!(
            "Los porcentajes suman {}; sobran {}",
            formatear_porcentaje_es(suma),
            formatear_porcentaje_es(sobra)
        ))
    }
}

/// Calcula la división en partes iguales distribuyendo el residuo deterministamente (INV-07, ESC-10).
/// Generada mediante IA pi del laboratorio para Entrega 6.
pub fn calcular_partes_iguales(
    monto_total: Decimal,
    participantes: Vec<(String, String)>,
) -> Result<Vec<CuotaParticipante>, String> {
    calcular_partes_iguales_con_precision(monto_total, participantes, 2)
}

pub fn calcular_partes_iguales_con_precision(
    monto_total: Decimal,
    mut participantes: Vec<(String, String)>,
    decimales: u32,
) -> Result<Vec<CuotaParticipante>, String> {
    if !(2..=8).contains(&decimales) {
        return Err("La precisión debe estar entre 2 y 8 decimales".to_string());
    }
    if participantes.is_empty() {
        return Err("Debe haber al menos un participante".to_string());
    }

    if monto_total <= Decimal::ZERO {
        return Err("El monto total debe ser mayor a cero".to_string());
    }

    if monto_total.normalize().scale() > decimales {
        return Err(format!(
            "El monto total no puede tener más de {decimales} decimales"
        ));
    }

    // Validar unicidad de participantes en partes iguales
    let mut set_part = std::collections::HashSet::new();
    for (id, _) in &participantes {
        if !set_part.insert(id) {
            return Err("Hay participantes duplicados en la división".to_string());
        }
    }

    // Ordenar participantes alfabéticamente por username en minúsculas
    participantes.sort_by_key(|a| a.1.to_lowercase());

    let n = Decimal::from(participantes.len());
    let cuota_base = (monto_total / n).trunc_with_scale(decimales);
    let mut residuo = monto_total - (cuota_base * n);
    let un_centimo = Decimal::new(1, decimales);

    let mut resultado = Vec::new();

    for (usuario_id, username) in participantes {
        let (monto, incluye_redondeo) = if residuo > Decimal::ZERO {
            let m = cuota_base + un_centimo;
            residuo -= un_centimo;
            (m, true)
        } else {
            (cuota_base, false)
        };

        resultado.push(CuotaParticipante {
            usuario_id,
            username,
            monto,
            porcentaje: None,
            incluye_redondeo,
        });
    }

    Ok(resultado)
}

/// Divide un gasto por porcentajes aplicando residuo alfabético si hay céntimos inexactos (RF-COM-05, INV-07).
pub fn dividir_porcentajes(
    monto_total: Decimal,
    participantes: Vec<ParticipanteGastoInput>,
) -> Result<Vec<CuotaParticipante>, String> {
    dividir_porcentajes_con_precision(monto_total, participantes, 2)
}

pub fn dividir_porcentajes_con_precision(
    monto_total: Decimal,
    mut participantes: Vec<ParticipanteGastoInput>,
    decimales: u32,
) -> Result<Vec<CuotaParticipante>, String> {
    if !(2..=8).contains(&decimales) {
        return Err("La precisión debe estar entre 2 y 8 decimales".to_string());
    }
    if participantes.is_empty() {
        return Err("Debe haber al menos un participante".to_string());
    }

    if monto_total <= Decimal::ZERO {
        return Err("El monto total debe ser mayor a cero".to_string());
    }

    if monto_total.normalize().scale() > decimales {
        return Err(format!(
            "El monto total no puede tener más de {decimales} decimales"
        ));
    }

    let porcentajes: Vec<Decimal> = participantes
        .iter()
        .map(|p| {
            p.valor.ok_or_else(|| {
                format!(
                    "El participante {} no tiene porcentaje asignado",
                    p.username
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;

    // Validar unicidad de participantes en porcentajes
    let mut set_part = std::collections::HashSet::new();
    for p in &participantes {
        if !set_part.insert(&p.usuario_id) {
            return Err("Hay participantes duplicados en la división".to_string());
        }
    }

    validar_porcentajes_division(&porcentajes)?;

    // Ordenar alfabéticamente por username
    participantes.sort_by_key(|a| a.username.to_lowercase());

    let mut cuotas_truncadas = Vec::with_capacity(participantes.len());
    let mut suma_truncada = Decimal::ZERO;

    for p in &participantes {
        let pct = p.valor.expect("validado");
        let parte = monto_total
            .checked_mul(pct)
            .and_then(|valor| valor.checked_div(Decimal::from(100)))
            .ok_or("El cálculo del porcentaje excede el rango permitido")?
            .trunc_with_scale(decimales);
        cuotas_truncadas.push((p.clone(), parte));
        suma_truncada += parte;
    }

    let mut residuo = monto_total - suma_truncada;
    let un_centimo = Decimal::new(1, decimales);
    let mut resultado = Vec::with_capacity(participantes.len());

    for (p, cuota_base) in cuotas_truncadas {
        let pct = p.valor.expect("validado");
        let (monto, incluye_redondeo) = if residuo > Decimal::ZERO {
            let m = cuota_base + un_centimo;
            residuo -= un_centimo;
            (m, true)
        } else {
            (cuota_base, false)
        };

        resultado.push(CuotaParticipante {
            usuario_id: p.usuario_id,
            username: p.username,
            monto,
            porcentaje: Some(pct),
            incluye_redondeo,
        });
    }

    Ok(resultado)
}

/// Divide un gasto por montos fijos, validando que sumen exactamente el total (RF-COM-05).
pub fn dividir_montos_fijos(
    monto_total: Decimal,
    participantes: Vec<ParticipanteGastoInput>,
) -> Result<Vec<CuotaParticipante>, String> {
    dividir_montos_fijos_con_precision(monto_total, participantes, 2)
}

pub fn dividir_montos_fijos_con_precision(
    monto_total: Decimal,
    participantes: Vec<ParticipanteGastoInput>,
    decimales: u32,
) -> Result<Vec<CuotaParticipante>, String> {
    if !(2..=8).contains(&decimales) {
        return Err("La precisión debe estar entre 2 y 8 decimales".to_string());
    }
    if participantes.is_empty() {
        return Err("Debe haber al menos un participante".to_string());
    }

    if monto_total <= Decimal::ZERO {
        return Err("El monto total debe ser mayor a cero".to_string());
    }

    if monto_total.normalize().scale() > decimales {
        return Err(format!(
            "El monto total no puede tener más de {decimales} decimales"
        ));
    }

    // Validar unicidad de participantes en porcentajes
    let mut set_part = std::collections::HashSet::new();
    for p in &participantes {
        if !set_part.insert(&p.usuario_id) {
            return Err("Hay participantes duplicados en la división".to_string());
        }
    }

    let mut suma = Decimal::ZERO;
    let mut resultado = Vec::with_capacity(participantes.len());

    for p in participantes {
        let monto_asignado = p
            .valor
            .ok_or_else(|| format!("El participante {} no tiene monto asignado", p.username))?;

        if monto_asignado <= Decimal::ZERO {
            return Err("Cada monto fijo debe ser estrictamente positivo".to_string());
        }

        if monto_asignado.normalize().scale() > decimales {
            return Err(format!(
                "Los montos fijos no pueden tener más de {decimales} decimales"
            ));
        }

        suma = suma
            .checked_add(monto_asignado)
            .ok_or("La suma de montos excede el rango permitido")?;
        resultado.push(CuotaParticipante {
            usuario_id: p.usuario_id,
            username: p.username,
            monto: monto_asignado,
            porcentaje: None,
            incluye_redondeo: false,
        });
    }

    if suma == monto_total {
        Ok(resultado)
    } else if suma < monto_total {
        let falta = monto_total - suma;
        Err(format!(
            "Los montos suman {}; faltan {}",
            formatear_monto_es(suma),
            formatear_monto_es(falta)
        ))
    } else {
        let sobra = suma - monto_total;
        Err(format!(
            "Los montos suman {}; sobran {}",
            formatear_monto_es(suma),
            formatear_monto_es(sobra)
        ))
    }
}

/// Despachador unificado de división de gastos según la regla seleccionada.
pub fn calcular_division(
    monto_total: Decimal,
    regla: ReglaDivision,
    participantes: Vec<ParticipanteGastoInput>,
) -> Result<Vec<CuotaParticipante>, String> {
    calcular_division_con_precision(monto_total, regla, participantes, 2)
}

pub fn calcular_division_con_precision(
    monto_total: Decimal,
    regla: ReglaDivision,
    participantes: Vec<ParticipanteGastoInput>,
    decimales: u32,
) -> Result<Vec<CuotaParticipante>, String> {
    if !(2..=8).contains(&decimales) {
        return Err("La precisión debe estar entre 2 y 8 decimales".to_string());
    }
    match regla {
        ReglaDivision::PartesIguales => {
            let pares: Vec<(String, String)> = participantes
                .into_iter()
                .map(|p| (p.usuario_id, p.username))
                .collect();
            calcular_partes_iguales_con_precision(monto_total, pares, decimales)
        }
        ReglaDivision::Porcentajes => {
            dividir_porcentajes_con_precision(monto_total, participantes, decimales)
        }
        ReglaDivision::MontosFijos => {
            dividir_montos_fijos_con_precision(monto_total, participantes, decimales)
        }
    }
}

/// Datos de un gasto con sus cuotas calculadas para la consolidación de balance.
#[derive(Debug, Clone)]
pub struct GastoParaBalance {
    pub pagado_por: String,
    pub monto: Decimal,
    pub cuotas: Vec<(String, Decimal)>, // (usuario_id, monto_cuota)
}

/// Calcula los balances de todos los miembros del grupo y garantiza el invariante INV-08 (suma cero).
pub fn calcular_balances(
    miembros: &[(String, String)], // (usuario_id, username)
    gastos: &[GastoParaBalance],
) -> Result<Vec<BalanceMiembro>, String> {
    let mut resultado = Vec::with_capacity(miembros.len());
    let mut suma_balances = Decimal::ZERO;

    for (user_id, username) in miembros {
        let mut total_pagado = Decimal::ZERO;
        let mut total_corresponde = Decimal::ZERO;

        for g in gastos {
            if &g.pagado_por == user_id {
                total_pagado += g.monto;
            }
            for (cuota_user_id, monto_cuota) in &g.cuotas {
                if cuota_user_id == user_id {
                    total_corresponde += *monto_cuota;
                }
            }
        }

        let balance = total_pagado - total_corresponde;
        suma_balances += balance;

        resultado.push(BalanceMiembro {
            usuario_id: user_id.clone(),
            username: username.clone(),
            pagado: total_pagado,
            le_corresponde: total_corresponde,
            balance,
        });
    }

    // Invariante INV-08: La suma de todos los balances debe ser exactamente 0.00
    if suma_balances != Decimal::ZERO {
        return Err(format!(
            "Invariante INV-08 violado: los balances no suman cero (suma = {})",
            suma_balances
        ));
    }

    Ok(resultado)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_ejemplo_seccion_2_4_partes_iguales() {
        // Ejemplo Sección 2.4: 100,00 entre ana, beto y carla
        let participantes = vec![
            ("id_beto".to_string(), "beto".to_string()),
            ("id_carla".to_string(), "carla".to_string()),
            ("id_ana".to_string(), "ana".to_string()),
        ];

        let cuotas = calcular_partes_iguales(dec!(100.00), participantes).unwrap();

        assert_eq!(cuotas.len(), 3);
        // ana recibe el residuo por orden alfabético
        assert_eq!(cuotas[0].username, "ana");
        assert_eq!(cuotas[0].monto, dec!(33.34));
        assert!(cuotas[0].incluye_redondeo);

        assert_eq!(cuotas[1].username, "beto");
        assert_eq!(cuotas[1].monto, dec!(33.33));
        assert!(!cuotas[1].incluye_redondeo);

        assert_eq!(cuotas[2].username, "carla");
        assert_eq!(cuotas[2].monto, dec!(33.33));
        assert!(!cuotas[2].incluye_redondeo);

        // Suma exacta = 100.00
        let total: Decimal = cuotas.iter().map(|c| c.monto).sum();
        assert_eq!(total, dec!(100.00));
    }

    #[test]
    fn test_ejemplo_seccion_2_4_porcentajes() {
        // Ejemplo Sección 2.4: 10,00 por porcentajes 33,33% · 33,33% · 33,34%
        let participantes = vec![
            ParticipanteGastoInput {
                usuario_id: "id_ana".into(),
                username: "ana".into(),
                valor: Some(dec!(33.33)),
            },
            ParticipanteGastoInput {
                usuario_id: "id_beto".into(),
                username: "beto".into(),
                valor: Some(dec!(33.33)),
            },
            ParticipanteGastoInput {
                usuario_id: "id_carla".into(),
                username: "carla".into(),
                valor: Some(dec!(33.34)),
            },
        ];

        let cuotas = dividir_porcentajes(dec!(10.00), participantes).unwrap();

        // 10 * 33.33% = 3.333 -> trunc 3.33 (ana)
        // 10 * 33.33% = 3.333 -> trunc 3.33 (beto)
        // 10 * 33.34% = 3.334 -> trunc 3.33 (carla)
        // Suma = 9.99, residuo = 0.01 -> se le da a ana (alfabético)
        assert_eq!(cuotas[0].username, "ana");
        assert_eq!(cuotas[0].monto, dec!(3.34));
        assert!(cuotas[0].incluye_redondeo);

        assert_eq!(cuotas[1].username, "beto");
        assert_eq!(cuotas[1].monto, dec!(3.33));
        assert!(!cuotas[1].incluye_redondeo);

        assert_eq!(cuotas[2].username, "carla");
        assert_eq!(cuotas[2].monto, dec!(3.33));
        assert!(!cuotas[2].incluye_redondeo);

        let total: Decimal = cuotas.iter().map(|c| c.monto).sum();
        assert_eq!(total, dec!(10.00));
        assert_eq!(cuotas[0].porcentaje, Some(dec!(33.33)));
        assert_eq!(cuotas[1].porcentaje, Some(dec!(33.33)));
        assert_eq!(cuotas[2].porcentaje, Some(dec!(33.34)));
    }

    #[test]
    fn test_rechazo_porcentajes_que_no_suman_100() {
        let pcts = vec![dec!(50.00), dec!(45.00)];
        let err = validar_porcentajes_division(&pcts).unwrap_err();
        assert_eq!(err, "Los porcentajes suman 95; faltan 5");

        let pcts_sobra = vec![dec!(50.00), dec!(55.00)];
        let err2 = validar_porcentajes_division(&pcts_sobra).unwrap_err();
        assert_eq!(err2, "Los porcentajes suman 105; sobran 5");
    }

    #[test]
    fn test_ejemplo_seccion_2_4_montos_fijos() {
        // Ejemplo Sección 2.4: 120,00 por montos fijos 50,00 · 40,00 · 30,00
        let participantes = vec![
            ParticipanteGastoInput {
                usuario_id: "id_ana".into(),
                username: "ana".into(),
                valor: Some(dec!(50.00)),
            },
            ParticipanteGastoInput {
                usuario_id: "id_beto".into(),
                username: "beto".into(),
                valor: Some(dec!(40.00)),
            },
            ParticipanteGastoInput {
                usuario_id: "id_carla".into(),
                username: "carla".into(),
                valor: Some(dec!(30.00)),
            },
        ];

        let cuotas = dividir_montos_fijos(dec!(120.00), participantes).unwrap();
        assert_eq!(cuotas.len(), 3);
        assert!(!cuotas.iter().any(|c| c.incluye_redondeo));
        let total: Decimal = cuotas.iter().map(|c| c.monto).sum();
        assert_eq!(total, dec!(120.00));
    }

    #[test]
    fn test_rechazo_montos_fijos_que_no_suman_total() {
        let participantes = vec![
            ParticipanteGastoInput {
                usuario_id: "id_ana".into(),
                username: "ana".into(),
                valor: Some(dec!(50.00)),
            },
            ParticipanteGastoInput {
                usuario_id: "id_beto".into(),
                username: "beto".into(),
                valor: Some(dec!(40.00)),
            },
            ParticipanteGastoInput {
                usuario_id: "id_carla".into(),
                username: "carla".into(),
                valor: Some(dec!(28.00)),
            },
        ];

        // Total 120.00 pero suman 118.00 -> faltan 2.00
        let err = dividir_montos_fijos(dec!(120.00), participantes).unwrap_err();
        assert_eq!(err, "Los montos suman 118,00; faltan 2,00");
    }

    #[test]
    fn test_ejemplo_seccion_2_5_balances_suma_cero() {
        // ana paga 100,00 en partes iguales
        // beto paga 60,00 por porcentajes (ana 50%, beto 25%, carla 25%)
        let miembros = vec![
            ("id_ana".to_string(), "ana".to_string()),
            ("id_beto".to_string(), "beto".to_string()),
            ("id_carla".to_string(), "carla".to_string()),
        ];

        let gastos = vec![
            GastoParaBalance {
                pagado_por: "id_ana".to_string(),
                monto: dec!(100.00),
                cuotas: vec![
                    ("id_ana".to_string(), dec!(33.34)),
                    ("id_beto".to_string(), dec!(33.33)),
                    ("id_carla".to_string(), dec!(33.33)),
                ],
            },
            GastoParaBalance {
                pagado_por: "id_beto".to_string(),
                monto: dec!(60.00),
                cuotas: vec![
                    ("id_ana".to_string(), dec!(30.00)),
                    ("id_beto".to_string(), dec!(15.00)),
                    ("id_carla".to_string(), dec!(15.00)),
                ],
            },
        ];

        let balances = calcular_balances(&miembros, &gastos).unwrap();

        // ana: pagó 100, le corresponde 63.34, balance +36.66
        let b_ana = balances.iter().find(|b| b.username == "ana").unwrap();
        assert_eq!(b_ana.pagado, dec!(100.00));
        assert_eq!(b_ana.le_corresponde, dec!(63.34));
        assert_eq!(b_ana.balance, dec!(36.66));

        // beto: pagó 60, le corresponde 48.33, balance +11.67
        let b_beto = balances.iter().find(|b| b.username == "beto").unwrap();
        assert_eq!(b_beto.pagado, dec!(60.00));
        assert_eq!(b_beto.le_corresponde, dec!(48.33));
        assert_eq!(b_beto.balance, dec!(11.67));

        // carla: pagó 0, le corresponde 48.33, balance -48.33
        let b_carla = balances.iter().find(|b| b.username == "carla").unwrap();
        assert_eq!(b_carla.pagado, dec!(0.00));
        assert_eq!(b_carla.le_corresponde, dec!(48.33));
        assert_eq!(b_carla.balance, dec!(-48.33));

        // Suma de balances = 0.00 (INV-08)
        let suma: Decimal = balances.iter().map(|b| b.balance).sum();
        assert_eq!(suma, dec!(0.00));
    }
}
