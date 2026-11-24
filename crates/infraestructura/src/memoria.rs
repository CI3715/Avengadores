use std::collections::HashMap;

use aplicacion::dtos::{ColisionImportacionDto, ResumenImportacionDto};
use aplicacion::errores::ErrorAplicacion;
use aplicacion::puertos::{RepositorioImportacion, RepositorioLibro};
use dominio::{fusionar_evento, ordenar_eventos_canonicamente, EventoLibro, ResultadoFusion};
use uuid::Uuid;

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

impl RepositorioImportacion for RepositorioEnMemoria {
    fn aplicar_importacion_transaccional(
        &mut self,
        eventos_candidatos: &[EventoLibro],
    ) -> Result<ResumenImportacionDto, ErrorAplicacion> {
        let mut existentes: HashMap<Uuid, EventoLibro> = self
            .eventos
            .iter()
            .map(|e| (e.id(), e.clone()))
            .collect();

        let mut nuevos_eventos = Vec::new();
        let mut nuevos = 0usize;
        let mut repetidos = 0usize;
        let mut rechazados = Vec::new();

        for candidato in eventos_candidatos {
            match fusionar_evento(&existentes, candidato.clone()) {
                ResultadoFusion::Aceptado => {
                    existentes.insert(candidato.id(), candidato.clone());
                    nuevos_eventos.push(candidato.clone());
                    nuevos += 1;
                }
                ResultadoFusion::YaExistente => {
                    repetidos += 1;
                }
                ResultadoFusion::RechazadoColision { id, motivo } => {
                    rechazados.push(ColisionImportacionDto {
                        id: id.to_string(),
                        motivo,
                    });
                }
            }
        }

        self.eventos.extend(nuevos_eventos);
        ordenar_eventos_canonicamente(&mut self.eventos);

        let mensaje_resumen = if rechazados.is_empty() {
            format!("{} nuevos, {} ya existían", nuevos, repetidos)
        } else {
            format!(
                "{} nuevos, {} ya existían, {} rechazados por colisión",
                nuevos,
                repetidos,
                rechazados.len()
            )
        };

        Ok(ResumenImportacionDto {
            nuevos,
            repetidos,
            rechazados,
            mensaje_resumen,
        })
    }
}
