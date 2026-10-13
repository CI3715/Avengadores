use rust_decimal::Decimal;

use crate::dtos::CuentaDto;
use crate::errores::ErrorAplicacion;
use crate::puertos::{GeneradorId, Reloj, RepositorioLibro};

pub struct CrearCuentaCmd {
    pub nombre: String,
    pub tipo: String,
    pub moneda: String,
    pub saldo_inicial: Decimal,
}

/// Nazareth: Caso de uso CrearCuenta (RF-LIB-01)
/// Orquesta la validación de unicidad de nombre, moneda, saldo inicial y emisión del evento CuentaCreada.
pub struct CrearCuentaUseCase<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> {
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R: RepositorioLibro, C: Reloj, G: GeneradorId> CrearCuentaUseCase<'a, R, C, G> {
    pub fn nuevo(
        repo: &'a mut R,
        reloj: &'a C,
        generador_id: &'a G,
        dispositivo: impl Into<String>,
    ) -> Self {
        Self {
            repo,
            reloj,
            generador_id,
            dispositivo: dispositivo.into(),
        }
    }

    pub fn ejecutar(&mut self, _cmd: CrearCuentaCmd) -> Result<CuentaDto, ErrorAplicacion> {
        // Nazareth: Implementa aquí el flujo de validaciones y emisión del evento
        todo!("Nazareth: implementar lógica de validación, persistencia del evento y retorno de CuentaDto")
    }
}
