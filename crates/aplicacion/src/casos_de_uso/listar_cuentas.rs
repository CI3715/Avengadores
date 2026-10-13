use crate::dtos::ResumenCuentasDto;
use crate::errores::ErrorAplicacion;
use crate::puertos::RepositorioLibro;

/// Nazareth: Caso de uso ListarCuentas (RF-LIB-01, INV-02)
/// Proyecta los eventos del libro y calcula los subtotales separados por moneda.
pub struct ListarCuentasUseCase<'a, R: RepositorioLibro> {
    pub repo: &'a R,
}

impl<'a, R: RepositorioLibro> ListarCuentasUseCase<'a, R> {
    pub fn nuevo(repo: &'a R) -> Self {
        Self { repo }
    }

    pub fn ejecutar(&self) -> Result<ResumenCuentasDto, ErrorAplicacion> {
        // Nazareth: Implementa aquí la proyección de eventos y el cálculo de subtotales por moneda
        todo!("Nazareth: implementar lectura de eventos, reconstrucción de cuentas y subtotales por moneda")
    }
}
