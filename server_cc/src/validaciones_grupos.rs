use std::collections::HashSet;

pub fn validar_nombre_grupo(nombre: &str) -> Result<String, String> {
    let nombre_trim = nombre.trim();

    if nombre_trim.is_empty() {
        return Err("El nombre del grupo es obligatorio".to_string());
    }

    Ok(nombre_trim.to_string())
}

pub fn validar_moneda_grupo(moneda: &str) -> Result<String, String> {
    let moneda_trim = moneda.trim();

    if moneda_trim.len() != 3 {
        return Err("La moneda debe tener exactamente tres letras".to_string());
    }

    if !moneda_trim.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err("La moneda debe tener exactamente tres letras".to_string());
    }

    Ok(moneda_trim.to_ascii_uppercase())
}

pub fn validar_actividad_grupo(actividad: Option<&str>) -> Result<Option<String>, String> {
    match actividad {
        Some(a) => {
            let trim = a.trim();
            if trim.is_empty() {
                Err("La actividad del grupo no puede estar vacía".to_string())
            } else {
                Ok(Some(trim.to_string()))
            }
        }
        None => Ok(None),
    }
}

pub fn validar_participantes_gasto(ids: &[&str]) -> Result<(), String> {
    if ids.is_empty() {
        return Err("La lista de participantes no puede estar vacía".to_string());
    }

    let mut vistos = HashSet::new();

    for &id in ids {
        if id.trim().is_empty() {
            return Err("Los identificadores de participantes no pueden estar vacíos".to_string());
        }

        if !vistos.insert(id) {
            return Err("Los identificadores de participantes no pueden repetirse".to_string());
        }
    }

    Ok(())
}

pub fn verificar_suma_cero(balances_centavos: &[i64]) -> Result<(), String> {
    let suma: i128 = balances_centavos.iter().map(|&x| i128::from(x)).sum();

    if suma != 0 {
        return Err(format!(
            "La suma de los balances es {suma:+} centavos y debe ser cero"
        ));
    }

    Ok(())
}
