pub mod carpeta;
pub mod git;

pub use carpeta::TransporteCarpetaCompartida;
pub use git::TransporteGit;

use std::collections::HashSet;

/// Genera el nombre de archivo canónico para un lote físico ordenable con padding de ceros.
pub fn generar_nombre_lote(dispositivo_id: &str, secuencia: u64) -> String {
    format!("lote_{}_{:08}.bin", dispositivo_id, secuencia)
}

/// Traduce códigos de error técnicos de transporte a mensajes amigables para el usuario (RNF-18).
pub fn formatear_error_transporte(error_tipo: &str) -> String {
    match error_tipo {
        "AuthFailed" => {
            "Las credenciales fueron rechazadas. Actualízalas en la configuración de sincronización."
                .to_string()
        }
        "Unreachable" => {
            "No se pudo llegar al repositorio o a la carpeta; se reintentará".to_string()
        }
        otro => format!("Error de transporte: {}", otro),
    }
}

/// Filtra los identificadores de lotes remotos descartando aquellos ya procesados y ordenándolos cronológicamente.
pub fn filtrar_lotes_no_procesados(disp: &[String], aplicados: &HashSet<String>) -> Vec<String> {
    let mut pendientes: Vec<String> = disp
        .iter()
        .filter(|lote| !aplicados.contains(*lote))
        .cloned()
        .collect();

    pendientes.sort();
    pendientes
}

/// Construye un mensaje semántico para commits automáticos de sincronización en Git.
pub fn construir_mensaje_commit_sync(dispositivo_id: &str, cant: usize) -> String {
    format!(
        "sync: dispositivo {} publica {} evento(s)",
        dispositivo_id, cant
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generar_nombre_lote_padding_ceros() {
        let nombre1 = generar_nombre_lote("laptop", 1);
        assert_eq!(nombre1, "lote_laptop_00000001.bin");

        let nombre42 = generar_nombre_lote("telefono", 42);
        assert_eq!(nombre42, "lote_telefono_00000042.bin");

        let nombre_grande = generar_nombre_lote("disp", 12345678);
        assert_eq!(nombre_grande, "lote_disp_12345678.bin");
    }

    #[test]
    fn test_formatear_error_transporte() {
        assert_eq!(
            formatear_error_transporte("AuthFailed"),
            "Las credenciales fueron rechazadas. Actualízalas en la configuración de sincronización."
        );
        assert_eq!(
            formatear_error_transporte("Unreachable"),
            "No se pudo llegar al repositorio o a la carpeta; se reintentará"
        );
        assert_eq!(
            formatear_error_transporte("Timeout"),
            "Error de transporte: Timeout"
        );
    }

    #[test]
    fn test_filtrar_lotes_no_procesados_orden_y_descarte() {
        let mut aplicados = HashSet::new();
        aplicados.insert("lote_001".to_string());
        aplicados.insert("lote_003".to_string());

        let disponibles = vec![
            "lote_004".to_string(),
            "lote_002".to_string(),
            "lote_001".to_string(),
            "lote_003".to_string(),
        ];

        let pendientes = filtrar_lotes_no_procesados(&disponibles, &aplicados);
        assert_eq!(pendientes, vec!["lote_002", "lote_004"]);
    }

    #[test]
    fn test_construir_mensaje_commit_sync() {
        let mensaje = construir_mensaje_commit_sync("laptop_beto", 2);
        assert_eq!(mensaje, "sync: dispositivo laptop_beto publica 2 evento(s)");

        let mensaje1 = construir_mensaje_commit_sync("movil", 1);
        assert_eq!(mensaje1, "sync: dispositivo movil publica 1 evento(s)");
    }
}
