use crate::dtos::cuenta_a_dto;
use dominio::{catalogo_base, Cuenta, CuentaCreada, ErrorDominio, EventoLibro, Monto, TipoCuenta};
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

///Caso de uso CrearCuenta (RF-LIB-01)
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

    pub fn ejecutar(&mut self, cmd: CrearCuentaCmd) -> Result<CuentaDto, ErrorAplicacion> {
        let nombre = cmd.nombre.trim().to_string();
        if nombre.is_empty() {
            return Err(ErrorDominio::NombreVacio { campo: "nombre" }.into());
        }
        // El contrato del repositorio exige comparar nombres sin distinguir mayúsculas.
        if self.repo.existe_cuenta_con_nombre(&nombre)? {
            return Err(ErrorDominio::NombreDuplicado {
                campo: "nombre",
                nombre,
            }
            .into());
        }
        let moneda_codigo = cmd.moneda.trim().to_uppercase();
        let moneda_opt = catalogo_base()
            .into_iter()
            .find(|m| m.codigo.as_str() == moneda_codigo);

        let (moneda, max_decimales) = if let Some(m) = moneda_opt {
            (m.codigo, m.decimales)
        } else {
            let personalizadas = self.repo.listar_monedas_personalizadas()?;
            let encontrada = personalizadas
                .into_iter()
                .find(|p| p.codigo.trim().to_uppercase() == moneda_codigo)
                .ok_or_else(|| ErrorDominio::MonedaDesconocida {
                    campo: "moneda",
                    moneda: cmd.moneda.clone(),
                })?;
            let cod = dominio::CodigoMoneda::de_str(&encontrada.codigo).ok_or_else(|| {
                ErrorDominio::MonedaDesconocida {
                    campo: "moneda",
                    moneda: cmd.moneda.clone(),
                }
            })?;
            (cod, encontrada.decimales)
        };

        // Validar la escala permitida para la moneda del saldo inicial
        if cmd.saldo_inicial.scale() > u32::from(max_decimales) {
            return Err(ErrorDominio::SaldoInvalido {
                campo: "saldo_inicial",
                mensaje: format!(
                    "El saldo inicial no puede tener más de {} decimales para {}.",
                    max_decimales,
                    moneda.as_str()
                ),
            }
            .into());
        }
        Monto::nuevo(cmd.saldo_inicial, moneda)?;
        let tipo = match cmd.tipo.as_str() {
            "efectivo" => TipoCuenta::Efectivo,
            "banco" => TipoCuenta::Banco,
            "billetera_digital" => TipoCuenta::BilleteraDigital,
            _ => {
                return Err(ErrorAplicacion::Validacion {
                    campo: "tipo",
                    mensaje: "Seleccione efectivo, banco o billetera digital".into(),
                })
            }
        };
        let cuenta = Cuenta::nueva(
            self.generador_id.nuevo_id(),
            nombre,
            tipo,
            moneda,
            cmd.saldo_inicial,
        )?;
        let evento = EventoLibro::CuentaCreada(CuentaCreada {
            id: self.generador_id.nuevo_id(),
            cuenta_id: cuenta.id,
            nombre: cuenta.nombre.clone(),
            tipo: cuenta.tipo,
            moneda: cuenta.moneda,
            saldo_inicial: cuenta.saldo_inicial,
            fecha_contable: Some(self.reloj.fecha_contable()),
            timestamp: self.reloj.ahora(),
            dispositivo_origen: self.dispositivo.clone(),
        });
        // Solo se devuelve éxito después de que el repositorio acepta el evento.
        self.repo.guardar_evento(&evento)?;
        Ok(cuenta_a_dto(&cuenta))
    }
}
