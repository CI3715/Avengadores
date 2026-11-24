use crate::evento::EventoLibro;
use std::collections::HashMap;
use uuid::Uuid;

/// Resultado de intentar fusionar un evento candidato en el conjunto existente.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ResultadoFusion {
    /// El evento no existía y fue aceptado para incorporación al libro.
    Aceptado,
    /// El evento ya existía con exactamente el mismo contenido (idempotencia INV-13/14).
    YaExistente,
    /// El evento tiene el mismo identificador que uno existente, pero su contenido difiere (RF-INT-02).
    RechazadoColision { id: Uuid, motivo: String },
}

/// Evalúa la fusión de un evento candidato contra el conjunto de eventos existentes indexados por UUID.
/// Preserva la inmutabilidad local y detecta colisiones maliciosas o inconsistentes.
pub fn fusionar_evento(
    existentes: &HashMap<Uuid, EventoLibro>,
    candidato: EventoLibro,
) -> ResultadoFusion {
    if let Some(actual) = existentes.get(&candidato.id()) {
        if actual == &candidato {
            ResultadoFusion::YaExistente
        } else {
            ResultadoFusion::RechazadoColision {
                id: candidato.id(),
                motivo: "Evento con identificador repetido y contenido distinto".to_string(),
            }
        }
    } else {
        ResultadoFusion::Aceptado
    }
}

/// Ordena un slice de eventos bajo el orden canónico estricto (INV-05):
/// 1. Momento de registro (`timestamp`)
/// 2. Dispositivo de origen (`dispositivo_origen`)
/// 3. Identificador único (`id`)
///
/// Esto garantiza que dos dispositivos con el mismo conjunto de eventos calculen
/// exactamente los mismos saldos, sin importar el orden en que recibieron los lotes.
pub fn ordenar_eventos_canonicamente(eventos: &mut [EventoLibro]) {
    eventos.sort_by(|a, b| {
        a.timestamp()
            .cmp(&b.timestamp())
            .then_with(|| a.dispositivo_origen().cmp(b.dispositivo_origen()))
            .then_with(|| a.id().cmp(&b.id()))
    });
}
