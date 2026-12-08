/// Convierte una versión semántica `"major.minor.patch"` (con prefijo `'v'` opcional)
/// en el entero `versionCode` de Android (`major * 10000 + minor * 100 + patch`).
pub fn calcular_version_code_android(version: &str) -> Result<u32, String> {
    let limpia = version.trim();
    let sin_prefijo = limpia.strip_prefix('v').unwrap_or(limpia);
    let mut partes = sin_prefijo.split('.');
    let major_str = partes
        .next()
        .ok_or_else(|| "La versión debe tener formato major.minor.patch".to_string())?;
    let minor_str = partes
        .next()
        .ok_or_else(|| "La versión debe tener formato major.minor.patch".to_string())?;
    let patch_str = partes
        .next()
        .ok_or_else(|| "La versión debe tener formato major.minor.patch".to_string())?;
    if partes.next().is_some() {
        return Err("La versión solo debe tener tres componentes (major.minor.patch)".to_string());
    }

    let major = major_str
        .parse::<u32>()
        .map_err(|_| format!("Componente major inválido: '{major_str}'"))?;
    let minor = minor_str
        .parse::<u32>()
        .map_err(|_| format!("Componente minor inválido: '{minor_str}'"))?;
    let patch = patch_str
        .parse::<u32>()
        .map_err(|_| format!("Componente patch inválido: '{patch_str}'"))?;

    if minor >= 100 || patch >= 100 {
        return Err("Los componentes minor y patch deben ser menores a 100".to_string());
    }

    major
        .checked_mul(10_000)
        .and_then(|v| v.checked_add(minor * 100))
        .and_then(|v| v.checked_add(patch))
        .ok_or_else(|| "La versión excede el rango de u32".to_string())
}

/// Verifica que el alias del keystore no esté vacío tras `trim()` y solo contenga
/// caracteres alfanuméricos ASCII, `-` o `_`.
pub fn validar_alias_keystore(alias: &str) -> Result<(), String> {
    let limpio = alias.trim();
    if limpio.is_empty() {
        return Err("El alias del keystore no puede estar vacío".to_string());
    }
    if !limpio
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(
            "El alias del keystore solo puede contener caracteres alfanuméricos, '-' o '_'"
                .to_string(),
        );
    }
    Ok(())
}

/// Verifica si el nombre de archivo corresponde a un instalador soportado en Release
/// (`.msi`, `.deb` o `.apk`, sin distinguir mayúsculas/minúsculas).
pub fn es_artefacto_release_valido(nombre_archivo: &str) -> bool {
    let limpio = nombre_archivo.trim().to_ascii_lowercase();
    limpio.ends_with(".msi") || limpio.ends_with(".deb") || limpio.ends_with(".apk")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_code_acepta_semver_con_o_sin_prefijo_v() {
        assert_eq!(calcular_version_code_android("1.0.0"), Ok(10_000));
        assert_eq!(calcular_version_code_android("v1.2.3"), Ok(10_203));
        assert_eq!(calcular_version_code_android(" 2.15.9 "), Ok(21_509));
    }

    #[test]
    fn version_code_rechaza_formatos_invalidos() {
        assert!(calcular_version_code_android("").is_err());
        assert!(calcular_version_code_android("1.0").is_err());
        assert!(calcular_version_code_android("1.0.0.1").is_err());
    }

    #[test]
    fn version_code_rechaza_componentes_no_numericos_o_fuera_de_rango() {
        assert!(calcular_version_code_android("1.a.0").is_err());
        assert!(calcular_version_code_android("1.100.0").is_err());
        assert!(calcular_version_code_android("1.0.100").is_err());
    }

    #[test]
    fn validar_alias_acepta_identificadores_validos() {
        assert!(validar_alias_keystore("cuentas_claras").is_ok());
        assert!(validar_alias_keystore("  avengadores-release-1 ").is_ok());
        assert!(validar_alias_keystore("Key01").is_ok());
    }

    #[test]
    fn validar_alias_rechaza_vacio_y_espacios_internos() {
        assert!(validar_alias_keystore("").is_err());
        assert!(validar_alias_keystore("   ").is_err());
        assert!(validar_alias_keystore("mi alias").is_err());
    }

    #[test]
    fn validar_alias_rechaza_simbolos_especiales() {
        assert!(validar_alias_keystore("alias/prod").is_err());
        assert!(validar_alias_keystore("alias@1").is_err());
        assert!(validar_alias_keystore("alias.key").is_err());
    }

    #[test]
    fn artefacto_release_reconoce_msi_deb_y_apk() {
        assert!(es_artefacto_release_valido("CuentasClaras_1.0.0_x64.msi"));
        assert!(es_artefacto_release_valido(
            "cuentas-claras_1.0.0_amd64.deb"
        ));
        assert!(es_artefacto_release_valido("app-universal-release.apk"));
    }

    #[test]
    fn artefacto_release_no_distingue_mayusculas_y_recorta_espacios() {
        assert!(es_artefacto_release_valido("  INSTALADOR.MSI  "));
        assert!(es_artefacto_release_valido("PAQUETE.DEB"));
        assert!(es_artefacto_release_valido("APP.APK"));
    }

    #[test]
    fn artefacto_release_rechaza_otras_extensiones() {
        assert!(!es_artefacto_release_valido("app.exe"));
        assert!(!es_artefacto_release_valido("app-unsigned.aab"));
        assert!(!es_artefacto_release_valido("SHA256SUMS.txt"));
    }
}
