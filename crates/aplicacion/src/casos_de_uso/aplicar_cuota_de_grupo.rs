use chrono::NaiveDate;
use dominio::{
    EventoLibro, GastoDeGrupoAplicado, Monto, TipoCategoria, CATEGORIA_GRUPO_POR_DEFECTO,
};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::{
    errores::ErrorAplicacion,
    proyeccion_e9::proyectar_categorias,
    puertos::{GeneradorId, Reloj, RepositorioSincronizacion},
    soporte_sync::{
        construir_glosa_gasto_grupo, existe_evento_servidor, validar_coincidencia_moneda,
    },
};

/// Genera un UUID determinista v5 para un evento de cuota derivado del servidor.
/// Asegura que dos dispositivos que descargan la misma cuota del servidor
/// produzcan el mismo identificador de evento (INV-13, E7-fix).
pub fn derivar_uuid_cuota_servidor(evento_servidor_id: &str) -> Uuid {
    Uuid::new_v5(&Uuid::NAMESPACE_OID, evento_servidor_id.trim().as_bytes())
}

/// Cuota recibida y asociada a una cuenta elegida en este dispositivo.
#[derive(Debug, Clone)]
pub struct AplicarCuotaDeGrupoDto {
    pub evento_servidor_id: String,
    pub usuario_id: String,
    pub grupo_id: String,
    pub gasto_id: String,
    pub nombre_grupo: String,
    pub concepto: String,
    pub cuenta_id: Uuid,
    pub moneda: String,
    pub monto: Decimal,
    pub fecha: NaiveDate,
    pub incluye_redondeo: bool,
    pub categoria_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReporteAplicarCuotas {
    pub aplicados: usize,
    pub duplicados_ignorados: usize,
}

pub struct AplicarCuotaDeGrupoUseCase<'a, R, C, G>
where
    R: RepositorioSincronizacion,
    C: Reloj,
    G: GeneradorId,
{
    pub repo: &'a mut R,
    pub reloj: &'a C,
    pub generador_id: &'a G,
    pub dispositivo: String,
}

impl<'a, R, C, G> AplicarCuotaDeGrupoUseCase<'a, R, C, G>
where
    R: RepositorioSincronizacion,
    C: Reloj,
    G: GeneradorId,
{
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

    pub fn ejecutar_con_metricas(
        &mut self,
        usuario_id: &str,
        cursor_esperado: i64,
        cursor_nuevo: i64,
        cuotas: &[AplicarCuotaDeGrupoDto],
    ) -> Result<ReporteAplicarCuotas, ErrorAplicacion> {
        if usuario_id.trim().is_empty() {
            return Err(validacion("usuario_id", "El usuario es obligatorio"));
        }

        let usuario_id = usuario_id.trim();
        let mut registrados = self.repo.eventos_servidor_aplicados(usuario_id)?;
        let eventos = self.repo.listar_eventos()?;
        let categorias = proyectar_categorias(&eventos);
        let mut nuevos = Vec::new();
        let mut duplicados_ignorados = 0;

        for cuota in cuotas {
            if cuota.usuario_id.trim() != usuario_id {
                return Err(validacion(
                    "usuario_id",
                    "La cuota pertenece a otro usuario",
                ));
            }

            let id_servidor = cuota.evento_servidor_id.trim();
            if id_servidor.is_empty() {
                return Err(validacion(
                    "evento_servidor_id",
                    "El identificador del evento es obligatorio",
                ));
            }

            // Un evento ya aplicado conserva la cuenta y el monto originales.
            if existe_evento_servidor(&registrados, id_servidor) {
                duplicados_ignorados += 1;
                continue;
            }

            if cuota.grupo_id.trim().is_empty() || cuota.gasto_id.trim().is_empty() {
                return Err(validacion(
                    "grupo_id",
                    "La cuota debe identificar el grupo y el gasto",
                ));
            }

            let cuenta = eventos
                .iter()
                .find_map(|evento| match evento {
                    EventoLibro::CuentaCreada(cuenta) if cuenta.cuenta_id == cuota.cuenta_id => {
                        Some(cuenta)
                    }
                    _ => None,
                })
                .ok_or_else(|| validacion("cuenta_id", "La cuenta seleccionada no existe"))?;

            validar_coincidencia_moneda(cuenta.moneda.as_str(), &cuota.moneda)
                .map_err(|mensaje| validacion("moneda", &mensaje))?;

            if cuota.monto <= Decimal::ZERO {
                return Err(validacion("monto", "La cuota debe ser mayor que cero"));
            }

            let monto = Monto::nuevo(cuota.monto, cuenta.moneda)?;

            let categoria_efectiva = match cuota.categoria_id.as_deref().map(str::trim) {
                Some(cid) if !cid.is_empty() => {
                    let cat = categorias.iter().find(|c| c.id == cid).ok_or_else(|| {
                        validacion(
                            "categoria_id",
                            "La categoría seleccionada para el grupo no existe",
                        )
                    })?;
                    if cat.archivada {
                        return Err(validacion(
                            "categoria_id",
                            "La categoría seleccionada para el grupo está archivada",
                        ));
                    }
                    if cat.tipo != TipoCategoria::Gasto {
                        return Err(validacion(
                            "categoria_id",
                            "La categoría del grupo debe ser de gasto",
                        ));
                    }
                    cid.to_string()
                }
                _ => CATEGORIA_GRUPO_POR_DEFECTO.to_string(),
            };

            let id = derivar_uuid_cuota_servidor(id_servidor);
            let timestamp_cuota = cuota
                .fecha
                .and_hms_opt(0, 0, 0)
                .expect("hora valida")
                .and_utc();

            nuevos.push(GastoDeGrupoAplicado {
                id,
                evento_servidor_id: id_servidor.to_string(),
                grupo_id: cuota.grupo_id.clone(),
                gasto_id: cuota.gasto_id.clone(),
                cuenta_id: cuota.cuenta_id,
                monto,
                descripcion: construir_glosa_gasto_grupo(
                    &cuota.nombre_grupo,
                    &cuota.concepto,
                    cuota.incluye_redondeo,
                ),
                fecha: cuota.fecha,
                incluye_redondeo: cuota.incluye_redondeo,
                categoria_id: Some(categoria_efectiva),
                timestamp: timestamp_cuota,
                dispositivo_origen: "servidor".to_string(),
            });

            // También evita repetir una cuota dentro de este mismo lote.
            registrados.insert(id_servidor.to_string());
        }

        let aplicados = self.repo.guardar_lote_con_cursor(
            usuario_id,
            cursor_esperado,
            cursor_nuevo,
            &nuevos,
        )?;

        Ok(ReporteAplicarCuotas {
            aplicados,
            duplicados_ignorados,
        })
    }

    pub fn ejecutar(
        &mut self,
        usuario_id: &str,
        cursor_esperado: i64,
        cursor_nuevo: i64,
        cuotas: &[AplicarCuotaDeGrupoDto],
    ) -> Result<usize, ErrorAplicacion> {
        self.ejecutar_con_metricas(usuario_id, cursor_esperado, cursor_nuevo, cuotas)
            .map(|r| r.aplicados)
    }
}

fn validacion(campo: &'static str, mensaje: &str) -> ErrorAplicacion {
    ErrorAplicacion::Validacion {
        campo,
        mensaje: mensaje.to_string(),
    }
}
