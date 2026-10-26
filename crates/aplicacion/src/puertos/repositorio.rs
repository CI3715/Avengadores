use dominio::EventoLibro;

use crate::errores::ErrorAplicacion;

/// Nazareth: Puerto del Repositorio del Libro
/// Define las operaciones que la aplicación necesita para persistir y consultar eventos.
pub trait RepositorioLibro: Send + Sync {
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion>;
    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion>;
    /// Comparar trim().to_lowercase() para ambos nombres. No requiere red.
    fn existe_cuenta_con_nombre(&self, nombre: &str) -> Result<bool, ErrorAplicacion>;

    /// Proyecta las tasas de cambio activas descartando las anuladas por TasaEliminada (INV-13, RF-CAM-03).
    fn listar_tasas_activas(&self) -> Result<Vec<dominio::TasaRegistrada>, ErrorAplicacion> {
        let eventos = self.listar_eventos()?;
        let mut eliminadas = std::collections::HashSet::new();
        for evento in &eventos {
            if let EventoLibro::TasaEliminada(e) = evento {
                eliminadas.insert(e.tasa_id);
            }
        }
        let mut tasas = Vec::new();
        for evento in eventos {
            if let EventoLibro::TasaRegistrada(e) = evento {
                if !eliminadas.contains(&e.id) {
                    tasas.push(e);
                }
            }
        }
        Ok(tasas)
    }

    /// Proyecta la moneda base activa del libro o retorna "USD" por defecto (INV-13, RF-CAM-02).
    fn obtener_moneda_base(&self) -> Result<String, ErrorAplicacion> {
        let eventos = self.listar_eventos()?;
        for evento in eventos.iter().rev() {
            if let EventoLibro::MonedaBaseCambiada(e) = evento {
                return Ok(e.nueva_moneda_base.clone());
            }
        }
        Ok("USD".to_string())
    }

    /// Proyecta las monedas personalizadas creadas en el libro (RF-CAM-01).
    fn listar_monedas_personalizadas(&self) -> Result<Vec<dominio::MonedaCreada>, ErrorAplicacion> {
        let eventos = self.listar_eventos()?;
        let mut monedas = Vec::new();
        let mut codigos = std::collections::HashSet::new();
        for evento in eventos {
            if let EventoLibro::MonedaCreada(e) = evento {
                let code_upper = e.codigo.trim().to_uppercase();
                if !codigos.contains(&code_upper) {
                    codigos.insert(code_upper);
                    monedas.push(e);
                }
            }
        }
        Ok(monedas)
    }
}
