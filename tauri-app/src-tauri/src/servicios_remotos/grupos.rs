//! Llamadas al servidor central para grupos, miembros, gastos compartidos y balances
//! (Entrega 6: RF-COM-01, RF-COM-02, RF-COM-04, RF-COM-05, RF-COM-08, INV-17, ESC-08).
//! Todas exigen el token de la sesión. Lo compartido vive en el servidor; nada del libro personal viaja aquí (INV-16).

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use aplicacion::dtos::ErrorValidacionDto;

use super::cliente::{ClienteServidor, ErrorClienteHttp};

/// Reglas de división de un gasto (RF-COM-05). Se escriben igual que en el servidor: "PARTES_IGUALES", etc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReglaDivision {
    PartesIguales,
    Porcentajes,
    MontosFijos,
}

/// Un grupo (GET /grupos y POST /grupos).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GrupoRemoto {
    pub id: String,
    pub nombre: String,
    pub descripcion: Option<String>,
    pub moneda: String,
    #[serde(default = "precision_grupo_por_defecto")]
    pub decimales: u32,
    pub actividad: Option<String>,
    pub creado_por: String,
    pub creado_en: String,
}

/// Invitación pendiente a un grupo. Antes de aceptar no se ven gastos ni balances (RF-COM-02).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InvitacionGrupoRemota {
    pub grupo_id: String,
    pub nombre_grupo: String,
    pub moneda: String,
    pub actividad: Option<String>,
    pub invitado_en: String,
}

/// Mis grupos e invitaciones pendientes (GET /grupos).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ListadoGruposRemoto {
    pub grupos: Vec<GrupoRemoto>,
    pub invitaciones_pendientes: Vec<InvitacionGrupoRemota>,
    #[serde(default)]
    pub es_copia_local: bool,
    #[serde(default)]
    pub actualizado_en: Option<String>,
}

/// Un miembro del grupo (o una invitación recién creada o respondida).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MiembroGrupoRemoto {
    pub id: String,
    pub grupo_id: String,
    pub usuario_id: String,
    pub username: String,
    pub nombre_visible: String,
    pub rol: String,    // "ADMIN" o "MIEMBRO"
    pub estado: String, // "ACEPTADO", "PENDIENTE" o "RECHAZADO"
}

/// Parte de un participante en un gasto, calculada y guardada por el servidor.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DivisionGastoRemota {
    pub usuario_id: String,
    pub username: String,
    pub monto: Decimal,
    pub porcentaje: Option<Decimal>,
    pub incluye_redondeo: bool,
}

/// Gasto compartido registrado en el grupo.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GastoRemoto {
    pub id: String,
    pub grupo_id: String,
    pub concepto: String,
    pub monto: Decimal,
    pub fecha: String,
    pub pagado_por: String,
    pub regla: ReglaDivision,
    pub divisiones: Vec<DivisionGastoRemota>,
    pub creado_en: String,
}

/// Balance de un miembro: lo que pagó menos lo que le corresponde (RF-COM-08).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BalanceRemoto {
    pub usuario_id: String,
    pub username: String,
    pub nombre_visible: String,
    pub pagado: Decimal,
    pub le_corresponde: Decimal,
    pub balance: Decimal,
}

/// Grupo con miembros, gastos y balances (GET /grupos/{id}); solo para miembros (INV-17).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GrupoDetalleRemoto {
    pub grupo: GrupoRemoto,
    pub miembros: Vec<MiembroGrupoRemoto>,
    pub gastos: Vec<GastoRemoto>,
    pub balances: Vec<BalanceRemoto>,
}

/// Datos para crear un grupo (POST /grupos).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CrearGrupoRemoto {
    pub nombre: String,
    pub descripcion: Option<String>,
    pub moneda: String,
    pub actividad: Option<String>,
}

/// Participante de un gasto: con porcentaje o monto fijo según la regla (en partes iguales va sin valor).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ParticipanteGastoRemoto {
    pub usuario_id: String,
    pub valor: Option<Decimal>,
}

/// Datos para registrar un gasto (POST /grupos/{id}/gastos). El servidor vuelve a validar y calcula la división.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegistrarGastoRemoto {
    pub concepto: String,
    pub monto: Decimal,
    pub fecha: String,
    pub pagado_por: String,
    pub regla: ReglaDivision,
    pub participantes: Vec<ParticipanteGastoRemoto>,
}

impl ClienteServidor {
    /// GET /grupos: mis grupos y las invitaciones que tengo pendientes.
    pub async fn listar_grupos(
        &self,
        token: &str,
    ) -> Result<ListadoGruposRemoto, ErrorValidacionDto> {
        let url = format!("{}/grupos", self.url_base());
        let resp = self.enviar_protegido(self.http.get(&url), token).await?;
        Self::leer_json(resp).await
    }

    /// POST /grupos: crea el grupo; quien lo crea queda como miembro y administrador (RF-COM-01).
    pub async fn crear_grupo(
        &self,
        token: &str,
        datos: &CrearGrupoRemoto,
    ) -> Result<GrupoRemoto, ErrorValidacionDto> {
        let url = format!("{}/grupos", self.url_base());
        let resp = self
            .enviar_protegido(
                self.http.post(&url).json(&serde_json::json!({
                    "nombre": datos.nombre,
                    "descripcion": datos.descripcion,
                    "moneda": datos.moneda.trim().to_ascii_uppercase(),
                    "actividad": datos.actividad,
                    "decimales": dominio::CodigoMoneda::de_str(
                        &datos.moneda.trim().to_ascii_uppercase(),
                    ).map(|moneda| u32::from(moneda.decimales()))
                })),
                token,
            )
            .await?;
        Self::leer_json(resp).await
    }

    /// POST /grupos/{id}/miembros: el administrador invita a un amigo (RF-COM-02).
    pub async fn invitar_miembro_grupo(
        &self,
        token: &str,
        grupo_id: &str,
        usuario_id: &str,
    ) -> Result<MiembroGrupoRemoto, ErrorValidacionDto> {
        let url = format!(
            "{}/grupos/{}/miembros",
            self.url_base(),
            Self::segmento_seguro(grupo_id)?
        );
        let cuerpo = serde_json::json!({ "usuario_id": usuario_id });
        let resp = self
            .enviar_protegido(self.http.post(&url).json(&cuerpo), token)
            .await?;
        Self::leer_json(resp).await
    }

    /// POST /grupos/{id}/miembros/yo/respuesta: el invitado acepta o rechaza (RF-COM-02).
    pub async fn responder_invitacion_grupo(
        &self,
        token: &str,
        grupo_id: &str,
        aceptar: bool,
    ) -> Result<MiembroGrupoRemoto, ErrorValidacionDto> {
        let url = format!(
            "{}/grupos/{}/miembros/yo/respuesta",
            self.url_base(),
            Self::segmento_seguro(grupo_id)?
        );
        let cuerpo = serde_json::json!({ "aceptar": aceptar });
        let resp = self
            .enviar_protegido(self.http.post(&url).json(&cuerpo), token)
            .await?;
        Self::leer_json(resp).await
    }

    /// GET /grupos/{id} detallado: conserva el estado HTTP para limpiar caché ante 404 y detectar red caída.
    pub async fn obtener_grupo_detallado(
        &self,
        token: &str,
        grupo_id: &str,
    ) -> Result<GrupoDetalleRemoto, ErrorClienteHttp> {
        let seg = Self::segmento_seguro(grupo_id).map_err(|dto| ErrorClienteHttp {
            status: None,
            es_error_red: false,
            es_deserializacion: false,
            dto,
        })?;
        let url = format!("{}/grupos/{}", self.url_base(), seg);
        let resp = self
            .enviar_protegido_detallado(self.http.get(&url), token)
            .await?;
        Self::leer_json_detallado(resp).await
    }

    /// GET /grupos/{id}: miembros, gastos y balances. Un no miembro recibe lo mismo que si el grupo no existiera (ESC-08).
    pub async fn obtener_grupo(
        &self,
        token: &str,
        grupo_id: &str,
    ) -> Result<GrupoDetalleRemoto, ErrorValidacionDto> {
        self.obtener_grupo_detallado(token, grupo_id)
            .await
            .map_err(Into::into)
    }

    /// POST /grupos/{id}/gastos detallado: separa red vs HTTP 4xx/5xx vs JSON para la cola offline.
    pub async fn registrar_gasto_con_idempotencia_detallado(
        &self,
        token: &str,
        grupo_id: &str,
        gasto: &RegistrarGastoRemoto,
        idempotency_key: Option<&str>,
    ) -> Result<GastoRemoto, ErrorClienteHttp> {
        let seg = Self::segmento_seguro(grupo_id).map_err(|dto| ErrorClienteHttp {
            status: None,
            es_error_red: false,
            es_deserializacion: false,
            dto,
        })?;
        let url = format!("{}/grupos/{}/gastos", self.url_base(), seg);
        let mut peticion = self.http.post(&url).json(gasto);
        if let Some(key) = idempotency_key {
            peticion = peticion.header("Idempotency-Key", key);
        }
        let resp = self.enviar_protegido_detallado(peticion, token).await?;
        Self::leer_json_detallado(resp).await
    }

    /// POST /grupos/{id}/gastos: registra un gasto con soporte opcional de clave de idempotencia (RNF-17, ESC-09).
    pub async fn registrar_gasto_con_idempotencia(
        &self,
        token: &str,
        grupo_id: &str,
        gasto: &RegistrarGastoRemoto,
        idempotency_key: Option<&str>,
    ) -> Result<GastoRemoto, ErrorValidacionDto> {
        self.registrar_gasto_con_idempotencia_detallado(token, grupo_id, gasto, idempotency_key)
            .await
            .map_err(Into::into)
    }

    /// POST /grupos/{id}/gastos: registra un gasto; el servidor valida y calcula la división que se guarda (RF-COM-04, RF-COM-05).
    pub async fn registrar_gasto(
        &self,
        token: &str,
        grupo_id: &str,
        gasto: &RegistrarGastoRemoto,
    ) -> Result<GastoRemoto, ErrorValidacionDto> {
        self.registrar_gasto_con_idempotencia(token, grupo_id, gasto, None)
            .await
    }
}

fn precision_grupo_por_defecto() -> u32 {
    2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lectura_detalle_de_grupo_del_servidor() {
        // Misma forma que GrupoDetalleResponseDto de server_cc (los decimales llegan como texto)
        let json = r#"{
            "grupo": {"id":"g1","nombre":"Viaje a Mérida","descripcion":null,"moneda":"USD","actividad":"Marzo","creado_por":"u1","creado_en":"2026-11-01T10:00:00Z"},
            "miembros": [{"id":"m1","grupo_id":"g1","usuario_id":"u1","username":"ana","nombre_visible":"Ana","rol":"ADMIN","estado":"ACEPTADO"}],
            "gastos": [{"id":"x1","grupo_id":"g1","concepto":"Cena","monto":"100.00","fecha":"2026-11-02","pagado_por":"u1","regla":"PARTES_IGUALES",
                        "divisiones":[{"usuario_id":"u1","username":"ana","monto":"100.00","porcentaje":null,"incluye_redondeo":false}],"creado_en":"2026-11-02T10:00:00Z"}],
            "balances": [{"usuario_id":"u1","username":"ana","nombre_visible":"Ana","pagado":"100.00","le_corresponde":"100.00","balance":"0.00"}]
        }"#;
        let detalle: GrupoDetalleRemoto = serde_json::from_str(json).unwrap();
        assert_eq!(detalle.gastos[0].regla, ReglaDivision::PartesIguales);
        assert_eq!(detalle.gastos[0].monto, Decimal::new(10000, 2));
        assert_eq!(detalle.balances[0].balance, Decimal::ZERO);
    }

    #[test]
    fn test_regla_se_envia_como_el_servidor_la_espera() {
        assert_eq!(
            serde_json::to_string(&ReglaDivision::MontosFijos).unwrap(),
            "\"MONTOS_FIJOS\""
        );
    }
}
