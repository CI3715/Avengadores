// Funciones generadas con pi del laboratorio para la Entrega 7.
// Revisadas antes de integrarlas en los casos de uso locales.

pub fn validar_coincidencia_moneda(
    cuenta_mon: &str,
    cuota_mon: &str,
) -> Result<(), String> {
    let cuenta_mon = cuenta_mon.trim();
    let cuota_mon = cuota_mon.trim();

    if cuenta_mon.is_empty() || cuota_mon.is_empty() {
        return Err("La moneda de la cuenta es incompatible con la moneda del grupo".to_string());
    }

    if cuenta_mon.eq_ignore_ascii_case(cuota_mon) {
        Ok(())
    } else {
        Err("La moneda de la cuenta es incompatible con la moneda del grupo".to_string())
    }
}

pub fn construir_glosa_gasto_grupo(
    grupo: &str,
    desc: &str,
    redondeo: bool,
) -> String {
    let grupo = grupo.trim();
    let desc = desc.trim();

    if redondeo {
        format!("{} · {} (incluye 1¢ de redondeo)", grupo, desc)
    } else {
        format!("{} · {}", grupo, desc)
    }
}

pub fn existe_evento_servidor(
    registrados: &std::collections::HashSet<String>,
    id_candidato: &str,
) -> bool {
    let id_candidato = id_candidato.trim();

    if id_candidato.is_empty() {
        return false;
    }

    registrados.contains(id_candidato)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_identificador_existente() {
        let registrados = HashSet::from(["evento123".to_string()]);
        assert!(existe_evento_servidor(&registrados, "evento123"));
    }

    #[test]
    fn test_identificador_inexistente() {
        let registrados = HashSet::from(["evento123".to_string()]);
        assert!(!existe_evento_servidor(&registrados, "evento456"));
    }

    #[test]
    fn test_identificador_existente_con_espacios() {
        let registrados = HashSet::from(["evento123".to_string()]);
        assert!(existe_evento_servidor(&registrados, "  evento123  "));
    }

    #[test]
    fn test_candidato_vacio_o_espacios() {
        let registrados = HashSet::from(["evento123".to_string()]);
        assert!(!existe_evento_servidor(&registrados, ""));
        assert!(!existe_evento_servidor(&registrados, "   "));
    }
}
