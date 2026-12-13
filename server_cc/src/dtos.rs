use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::division::{ParticipanteGastoInput, ReglaDivision};

#[derive(Deserialize)]
pub struct RegistroRequestDto {
    pub nombre_de_usuario: String,
    pub nombre_visible: String,
    pub correo: String,
    pub contrasena: String,
}

#[derive(Deserialize)]
pub struct LoginRequestDto {
    pub correo: String,
    pub contrasena: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UsuarioRespuestaDto {
    pub id: String,
    pub nombre_de_usuario: String,
    pub nombre_visible: String,
    pub correo: String,
    pub creado_en: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRespuestaDto {
    pub token: String,
    pub expira_en: String,
    pub usuario: UsuarioRespuestaDto,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorRespuestaDto {
    pub codigo: String,
    pub mensaje: String,
    pub campo: Option<String>,
}

impl From<crate::db::UsuarioDb> for UsuarioRespuestaDto {
    fn from(usuario: crate::db::UsuarioDb) -> Self {
        Self {
            id: usuario.id,
            nombre_de_usuario: usuario.username,
            nombre_visible: usuario.nombre_visible,
            correo: usuario.correo_original,
            creado_en: usuario.creado_en,
        }
    }
}

// =========================================================================
// DTOs de Directorio y Amistades (Entrega 6 - RF-SOC-04, 05, 06)
// =========================================================================

#[derive(Debug, Deserialize)]
pub struct BuscarUsuarioQueryDto {
    pub usuario: String,
}

/// Perfil público que NO expone correo electrónico (RF-SOC-04).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsuarioPerfilPublicoDto {
    pub id: String,
    pub username: String,
    pub nombre_visible: String,
}

#[derive(Debug, Deserialize)]
pub struct InvitarAmigoRequestDto {
    pub usuario_id: String,
}

#[derive(Debug, Deserialize)]
pub struct RespuestaAmistadRequestDto {
    pub aceptar: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmistadResponseDto {
    pub id: String,
    pub usuario_emisor_id: String,
    pub usuario_receptor_id: String,
    pub estado: String,
    pub creado_en: String,
    pub respondido_en: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmigoItemDto {
    pub amistad_id: String,
    pub usuario_id: String,
    pub username: String,
    pub nombre_visible: String,
    pub desde: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvitacionAmistadItemDto {
    pub amistad_id: String,
    pub usuario_id: String,
    pub username: String,
    pub nombre_visible: String,
    pub fecha: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListadoAmistadesResponseDto {
    pub amigos: Vec<AmigoItemDto>,
    pub invitaciones_recibidas: Vec<InvitacionAmistadItemDto>,
    pub invitaciones_enviadas: Vec<InvitacionAmistadItemDto>,
}

// =========================================================================
// DTOs de Grupos y Miembros (Entrega 6 - RF-COM-01, 02)
// =========================================================================

#[derive(Debug, Deserialize)]
pub struct CrearGrupoRequestDto {
    pub nombre: String,
    pub descripcion: Option<String>,
    pub moneda: String,
    #[serde(default)]
    pub decimales: Option<u32>,
    pub actividad: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrupoResponseDto {
    pub id: String,
    pub nombre: String,
    pub descripcion: Option<String>,
    pub moneda: String,
    pub decimales: u32,
    pub actividad: Option<String>,
    pub creado_por: String,
    pub creado_en: String,
    pub cantidad_miembros: u32,
    pub cantidad_gastos: u32,
}

#[derive(Debug, Deserialize)]
pub struct InvitarMiembroGrupoRequestDto {
    pub usuario_id: String,
}

#[derive(Debug, Deserialize)]
pub struct RespuestaInvitacionGrupoRequestDto {
    pub aceptar: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiembroGrupoResponseDto {
    pub id: String,
    pub grupo_id: String,
    pub usuario_id: String,
    pub username: String,
    pub nombre_visible: String,
    pub rol: String,
    pub estado: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvitacionGrupoItemDto {
    pub grupo_id: String,
    pub nombre_grupo: String,
    pub moneda: String,
    pub actividad: Option<String>,
    pub invitado_en: String,
    pub invitado_por_username: String,
    pub invitado_por_nombre: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListadoMisGruposResponseDto {
    pub grupos: Vec<GrupoResponseDto>,
    pub invitaciones_pendientes: Vec<InvitacionGrupoItemDto>,
}

// =========================================================================
// DTOs de Gastos Compartidos y Balances (Entrega 6 - RF-COM-04, 05, 08)
// =========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistrarGastoRequestDto {
    pub concepto: String,
    pub monto: Decimal,
    pub fecha: String,
    pub pagado_por: String,
    pub regla: ReglaDivision,
    pub participantes: Vec<ParticipanteGastoInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GastoDivisionItemDto {
    pub usuario_id: String,
    pub username: String,
    pub monto: Decimal,
    pub porcentaje: Option<Decimal>,
    pub incluye_redondeo: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GastoResponseDto {
    pub id: String,
    pub grupo_id: String,
    pub concepto: String,
    pub monto: Decimal,
    pub fecha: String,
    pub pagado_por: String,
    pub regla: ReglaDivision,
    pub divisiones: Vec<GastoDivisionItemDto>,
    pub creado_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceMiembroDto {
    pub usuario_id: String,
    pub username: String,
    pub nombre_visible: String,
    pub pagado: Decimal,
    pub le_corresponde: Decimal,
    pub balance: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrupoDetalleResponseDto {
    pub grupo: GrupoResponseDto,
    pub miembros: Vec<MiembroGrupoResponseDto>,
    pub gastos: Vec<GastoResponseDto>,
    pub balances: Vec<BalanceMiembroDto>,
    pub invitaciones_pendientes: Vec<InvitacionGrupoItemDto>,
}

// =========================================================================
// DTOs de Sincronización y Registro de Cambios (Entrega 7 - RF-COM-10, RNF-17)
// =========================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CambioEventoDto {
    pub id: String,
    pub posicion: i64,
    pub grupo_id: String,
    pub gasto_id: String,
    pub nombre_grupo: String,
    pub concepto: String,
    pub monto: Decimal,
    pub moneda: String,
    pub fecha: String,
    pub incluye_redondeo: bool,
    pub creado_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CambiosResponseDto {
    pub eventos: Vec<CambioEventoDto>,
    pub nuevo_cursor: i64,
    pub quedan_mas: bool,
}

#[derive(Debug, Deserialize)]
pub struct CursorParamsDto {
    pub desde: Option<i64>,
    pub limite: Option<usize>,
}
