use dominio::EventoLibro;

use crate::errores::ErrorAplicacion;

pub trait RepositorioLibro: Send + Sync {
    fn es_movimiento_de_grupo(
        &self,
        movimiento_id: &uuid::Uuid,
    ) -> Result<bool, ErrorAplicacion> {
        Ok(self.listar_eventos()?.iter().any(|evento| {
            matches!(
                evento,
                EventoLibro::GastoDeGrupoAplicado(gasto)
                    if gasto.id == *movimiento_id
            )
        }))
    }
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion>;

    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion>;

    fn existe_cuenta_con_nombre(&self, nombre: &str) -> Result<bool, ErrorAplicacion>;

    fn listar_tasas_registradas(&self) -> Result<Vec<dominio::TasaRegistrada>, ErrorAplicacion> {
        Ok(eventos_unicos(self.listar_eventos()?)?
            .into_iter()
            .filter_map(|evento| {
                if let EventoLibro::TasaRegistrada(tasa) = evento {
                    Some(tasa)
                } else {
                    None
                }
            })
            .collect())
    }

    fn listar_tasas_activas(&self) -> Result<Vec<dominio::TasaRegistrada>, ErrorAplicacion> {
        let eliminadas: std::collections::HashSet<_> = self
            .listar_eventos()?
            .into_iter()
            .filter_map(|evento| {
                if let EventoLibro::TasaEliminada(tasa) = evento {
                    Some(tasa.tasa_id)
                } else {
                    None
                }
            })
            .collect();

        Ok(self
            .listar_tasas_registradas()?
            .into_iter()
            .filter(|tasa| !eliminadas.contains(&tasa.id))
            .collect())
    }

    fn obtener_tasa_por_id(
        &self,
        id: &str,
    ) -> Result<Option<dominio::TasaRegistrada>, ErrorAplicacion> {
        Ok(self
            .listar_tasas_activas()?
            .into_iter()
            .find(|tasa| tasa.id.to_string() == id))
    }

    // Se usa el evento existente porque el Moneda del dominio
    // todavía no permite representar códigos personalizados.
    fn listar_monedas_propias(&self) -> Result<Vec<dominio::MonedaCreada>, ErrorAplicacion> {
        self.listar_monedas_personalizadas()
    }

    fn obtener_saldos_cuentas_a_fecha(
        &self,
        fecha: chrono::NaiveDate,
    ) -> Result<Vec<(dominio::Cuenta, rust_decimal::Decimal)>, ErrorAplicacion> {
        crate::soporte_entrega4::saldos_cuentas_a_fecha(&self.listar_eventos()?, fecha)
    }

    fn obtener_moneda_base(&self) -> Result<String, ErrorAplicacion> {
        let eventos = self.listar_eventos()?;

        for evento in eventos.iter().rev() {
            if let EventoLibro::MonedaBaseCambiada(cambio) = evento {
                return Ok(cambio.nueva_moneda_base.clone());
            }
        }

        Ok("USD".into())
    }

    fn listar_monedas_personalizadas(&self) -> Result<Vec<dominio::MonedaCreada>, ErrorAplicacion> {
        let eventos = self.listar_eventos()?;
        let mut monedas = Vec::new();
        let mut codigos = std::collections::HashSet::new();

        for evento in eventos {
            if let EventoLibro::MonedaCreada(moneda) = evento {
                let codigo = moneda.codigo.trim().to_uppercase();

                if codigos.insert(codigo) {
                    monedas.push(moneda);
                }
            }
        }

        Ok(monedas)
    }
}

fn eventos_unicos(eventos: Vec<EventoLibro>) -> Result<Vec<EventoLibro>, ErrorAplicacion> {
    let mut vistos = std::collections::HashMap::new();
    let mut salida = Vec::new();

    for evento in eventos {
        if let Some(anterior) = vistos.get(&evento.id()) {
            if anterior != &evento {
                return Err(crate::errores::validacion(
                    "evento",
                    "Un ID de evento tiene datos distintos",
                ));
            }
        } else {
            vistos.insert(evento.id(), evento.clone());
            salida.push(evento);
        }
    }

    Ok(salida)
}
