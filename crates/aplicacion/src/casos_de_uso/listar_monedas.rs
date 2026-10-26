use dominio::catalogo_base;

use crate::dtos::MonedaDto;

/// Nazareth: Caso de uso ListarMonedas (RF-CAM-01)
pub struct ListarMonedasUseCase;

impl ListarMonedasUseCase {
    pub fn nuevo() -> Self {
        Self
    }

    pub fn ejecutar(&self) -> Vec<MonedaDto> {
        catalogo_base()
            .into_iter()
            .map(|m| MonedaDto {
                codigo: m.codigo.as_str().to_string(),
                nombre: m.nombre,
                simbolo: m.simbolo,
                decimales: m.decimales,
                es_de_fabrica: true,
            })
            .collect()
    }
}

impl Default for ListarMonedasUseCase {
    fn default() -> Self {
        Self::nuevo()
    }
}
