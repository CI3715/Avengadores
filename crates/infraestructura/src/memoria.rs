use std::collections::{HashMap, HashSet};

use aplicacion::dtos::{ColisionImportacionDto, ResumenImportacionDto};
use aplicacion::errores::ErrorAplicacion;
use aplicacion::puertos::{RepositorioImportacion, RepositorioLibro, RepositorioSincronizacion};
use dominio::{
    fusionar_evento, ordenar_eventos_canonicamente, EventoLibro, GastoDeGrupoAplicado,
    ResultadoFusion,
};
use uuid::Uuid;

fn error_sync_memoria(mensaje: impl std::fmt::Display) -> ErrorAplicacion {
    ErrorAplicacion::Repositorio(format!("Error de sincronización en memoria: {mensaje}"))
}

/// Implementacion en memoria del puerto RepositorioLibro.
/// Provee un entorno de persistencia volatil con semántica equivalente a SQLite
/// para pruebas unitarias y de contrato rapidas sin interactuar con disco.
#[derive(Debug, Default)]
pub struct RepositorioEnMemoria {
    eventos: Vec<EventoLibro>,
    sync_cursores: HashMap<String, i64>,
    sync_aplicados: HashMap<String, HashSet<String>>,
    sync_locales: HashSet<Uuid>,
}

impl RepositorioEnMemoria {
    pub fn nuevo() -> Self {
        Self::default()
    }
}

impl RepositorioLibro for RepositorioEnMemoria {
    /// Inserta el evento respetando idempotencia por identificador (INV-13)
    /// y rechazando colisiones de identidad con datos distintos.
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion> {
        let id = evento.id();
        if let Some(anterior) = self.eventos.iter().find(|e| e.id() == id) {
            if anterior == evento {
                return Ok(());
            }
            return Err(ErrorAplicacion::Validacion {
                campo: "evento",
                mensaje: format!(
                    "Colisión de identidad para el evento {}: ya existe con datos distintos",
                    id
                ),
            });
        }
        self.eventos.push(evento.clone());
        Ok(())
    }

    /// Retorna una copia ordenada canónicamente de los eventos acumulados en memoria.
    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion> {
        let mut copia = self.eventos.clone();
        ordenar_eventos_canonicamente(&mut copia);
        Ok(copia)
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
        let mut existentes: HashMap<Uuid, EventoLibro> =
            self.eventos.iter().map(|e| (e.id(), e.clone())).collect();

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

impl RepositorioSincronizacion for RepositorioEnMemoria {
    fn obtener_cursor(&self, usuario_id: &str) -> Result<i64, ErrorAplicacion> {
        let usuario_id = usuario_id.trim();
        if usuario_id.is_empty() {
            return Err(error_sync_memoria(
                "El usuario de sincronización es obligatorio",
            ));
        }
        Ok(*self.sync_cursores.get(usuario_id).unwrap_or(&0))
    }

    fn eventos_servidor_aplicados(
        &self,
        usuario_id: &str,
    ) -> Result<HashSet<String>, ErrorAplicacion> {
        let usuario_id = usuario_id.trim();
        if usuario_id.is_empty() {
            return Err(error_sync_memoria(
                "El usuario de sincronización es obligatorio",
            ));
        }
        Ok(self
            .sync_aplicados
            .get(usuario_id)
            .cloned()
            .unwrap_or_default())
    }

    fn guardar_lote_con_cursor(
        &mut self,
        usuario_id: &str,
        cursor_esperado: i64,
        cursor_nuevo: i64,
        cuotas: &[GastoDeGrupoAplicado],
    ) -> Result<usize, ErrorAplicacion> {
        let usuario_id = usuario_id.trim();
        if usuario_id.is_empty() {
            return Err(error_sync_memoria(
                "El usuario de sincronización es obligatorio",
            ));
        }

        if cursor_esperado < 0 || cursor_nuevo < 0 {
            return Err(error_sync_memoria("El cursor no puede ser negativo"));
        }

        if !cuotas.is_empty() && cursor_nuevo < cursor_esperado {
            return Err(error_sync_memoria(
                "El cursor de un lote no puede retroceder",
            ));
        }

        let actual = *self.sync_cursores.get(usuario_id).unwrap_or(&0);
        if actual != cursor_esperado {
            return Err(error_sync_memoria(
                "El cursor cambió durante la sincronización. Vuelve a consultar los cambios",
            ));
        }

        // Trabajar sobre copias locales para garantizar atomicidad completa en caso de error.
        let mut nuevos_eventos = Vec::new();
        let mut aplicados_usuario = self
            .sync_aplicados
            .get(usuario_id)
            .cloned()
            .unwrap_or_default();
        let mut locales_registrados = self.sync_locales.clone();
        let mut eventos_por_id: HashMap<Uuid, EventoLibro> =
            self.eventos.iter().map(|e| (e.id(), e.clone())).collect();
        let mut insertados = 0usize;

        for cuota in cuotas {
            let id_servidor = cuota.evento_servidor_id.trim();
            if id_servidor.is_empty() {
                return Err(error_sync_memoria(
                    "El identificador del evento es obligatorio",
                ));
            }

            if aplicados_usuario.contains(id_servidor) {
                continue;
            }

            let mut normalizada = cuota.clone();
            normalizada.evento_servidor_id = id_servidor.to_string();
            let evento = EventoLibro::GastoDeGrupoAplicado(normalizada);
            let id_local = evento.id();

            if let Some(existente) = eventos_por_id.get(&id_local) {
                if existente != &evento {
                    return Err(error_sync_memoria(format!(
                        "Colisión de identidad para cuota {}: ya existe con contenido distinto",
                        id_local
                    )));
                }
                aplicados_usuario.insert(id_servidor.to_string());
                locales_registrados.insert(id_local);
                continue;
            }

            if !locales_registrados.insert(id_local) {
                return Err(error_sync_memoria(format!(
                    "Identificador local {} ya vinculado a otro evento de servidor",
                    id_local
                )));
            }

            aplicados_usuario.insert(id_servidor.to_string());
            eventos_por_id.insert(id_local, evento.clone());
            nuevos_eventos.push(evento);
            insertados += 1;
        }

        self.eventos.extend(nuevos_eventos);
        ordenar_eventos_canonicamente(&mut self.eventos);
        self.sync_aplicados
            .insert(usuario_id.to_string(), aplicados_usuario);
        self.sync_locales = locales_registrados;
        self.sync_cursores
            .insert(usuario_id.to_string(), cursor_nuevo);

        Ok(insertados)
    }
}
