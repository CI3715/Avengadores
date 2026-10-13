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
            match evento {
                EventoLibro::CuentaCreada(cuenta) => {
                    if cuenta.nombre.trim().to_lowercase() == nombre_normalizado {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }
}
