use aplicacion::errores::ErrorAplicacion;
use aplicacion::puertos::RepositorioLibro;
use dominio::EventoLibro;

/// Implementacion en memoria del puerto RepositorioLibro.
/// Provee un entorno de persistencia volatil para pruebas unitarias rapidas
/// sin interactuar con el motor SQLite ni con el disco fisico.
#[derive(Debug, Default)]
pub struct RepositorioEnMemoria {
    pub eventos: Vec<EventoLibro>,
}

impl RepositorioEnMemoria {
    pub fn nuevo() -> Self {
        Self {
            eventos: Vec::new(),
        }
    }

    /// Recupera las tasas de cambio activas en memoria, descartando aquellas
    /// anuladas por un evento TasaEliminada (INV-13, RF-CAM-03, RF-CAM-06).
    pub fn listar_tasas_activas(&self) -> Result<Vec<dominio::TasaRegistrada>, ErrorAplicacion> {
        let eventos = <Self as RepositorioLibro>::listar_eventos(self)?;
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

    /// Recupera las monedas personalizadas creadas por el usuario en el libro (RF-CAM-01, INV-13).
    /// Descarta duplicados de código garantizando unicidad insensible a mayúsculas.
    pub fn listar_monedas_personalizadas(&self) -> Result<Vec<dominio::MonedaCreada>, ErrorAplicacion> {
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

    /// Determina la moneda base activa del libro recuperando el último evento MonedaBaseCambiada.
    /// Si no se ha emitido ningún cambio de moneda base, retorna por defecto "USD" (INV-13, RF-CAM-02).
    pub fn obtener_moneda_base(&self) -> Result<String, ErrorAplicacion> {
        let eventos = self.listar_eventos()?;
        for evento in eventos.iter().rev() {
            if let EventoLibro::MonedaBaseCambiada(e) = evento {
                return Ok(e.nueva_moneda_base.clone());
            }
        }
        Ok("USD".to_string())
    }
}

impl RepositorioLibro for RepositorioEnMemoria {
    /// Inserta el evento en el vector local respetando idempotencia por identificador (INV-13).
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion> {
        let id = evento.id();
        if self.eventos.iter().any(|e| e.id() == id) {
            return Ok(());
        }
        self.eventos.push(evento.clone());
        Ok(())
    }

    /// Retorna una copia de la secuencia de eventos acumulados en memoria.
    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion> {
        Ok(self.eventos.clone())
    }

    /// Comprueba la existencia de una cuenta por coincidencia exacta insensible a mayusculas.
    fn existe_cuenta_con_nombre(&self, nombre: &str) -> Result<bool, ErrorAplicacion> {
        let nombre_normalizado = nombre.trim().to_lowercase();
        for evento in &self.eventos {
            if let EventoLibro::CuentaCreada(cuenta) = evento {
                if cuenta.nombre.trim().to_lowercase() == nombre_normalizado {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}
