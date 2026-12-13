mod migraciones;

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension, Result};
use rust_decimal::Decimal;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

use crate::{
    division::{self, GastoParaBalance, ReglaDivision},
    dtos::{
        AmigoItemDto, AmistadResponseDto, BalanceMiembroDto, CambioEventoDto, GastoDivisionItemDto,
        GastoResponseDto, GrupoDetalleResponseDto, GrupoResponseDto, InvitacionAmistadItemDto,
        InvitacionGrupoItemDto, ListadoAmistadesResponseDto, ListadoMisGruposResponseDto,
        MiembroGrupoResponseDto, UsuarioPerfilPublicoDto,
    },
    errores::ApiError,
};

/// Tipo de contenedor para la conexión compartida thread-safe a SQLite en Axum.
pub type DbPool = Arc<Mutex<Connection>>;

/// Representación en base de datos de un usuario en el servidor central.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsuarioDb {
    pub id: String,
    pub username: String,
    pub nombre_visible: String,
    pub correo_normalizado: String,
    pub correo_original: String,
    pub password_hash: String,
    pub creado_en: String,
}

/// Rol de un miembro dentro de un grupo colaborativo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RolMiembro {
    Admin,
    Miembro,
}

impl RolMiembro {
    pub fn as_str(&self) -> &'static str {
        match self {
            RolMiembro::Admin => "ADMIN",
            RolMiembro::Miembro => "MIEMBRO",
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Self {
        match s {
            "ADMIN" => RolMiembro::Admin,
            _ => RolMiembro::Miembro,
        }
    }
}

impl std::str::FromStr for RolMiembro {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Ok(Self::from_str(s))
    }
}

/// Registro de una relación o solicitud de amistad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmistadDb {
    pub id: String,
    pub usuario_emisor_id: String,
    pub usuario_receptor_id: String,
    pub estado: String,
    pub creado_en: String,
    pub respondido_en: Option<String>,
}

/// Registro de un grupo en base de datos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrupoDb {
    pub id: String,
    pub nombre: String,
    pub descripcion: Option<String>,
    pub moneda: String,
    pub actividad: Option<String>,
    pub creado_por: String,
    pub creado_en: String,
}

/// Registro en base de datos de un cambio asignado a un usuario para sincronización (Entrega 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsuarioCambioDb {
    pub id: String,
    pub usuario_id: String,
    pub posicion: i64,
    pub grupo_id: String,
    pub gasto_id: String,
    pub nombre_grupo: String,
    pub concepto: String,
    pub monto_cuota: String,
    pub moneda: String,
    pub fecha: String,
    pub incluye_redondeo: bool,
    pub creado_en: String,
}

/// Registro en base de datos de una clave de idempotencia procesada (Entrega 7 - RNF-17).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdempotenciaClaveDb {
    pub clave: String,
    pub usuario_id: String,
    pub ruta: String,
    pub request_hash: String,
    pub response_status: u16,
    pub response_body: String,
    pub creado_en: String,
}

/// Inicializa la base de datos de SQLite para el servidor central y aplica el DDL completo.
pub fn inicializar_db(ruta: &str) -> Result<DbPool> {
    let mut conn = Connection::open(ruta)?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA journal_mode = WAL;",
    )?;
    migraciones::aplicar(&mut conn)?;

    Ok(Arc::new(Mutex::new(conn)))
}

// =========================================================================
// Consultas de Usuarios
// =========================================================================

pub fn insertar_usuario(pool: &DbPool, usuario: &UsuarioDb) -> Result<()> {
    let conn = pool.lock().map_err(|_| {
        rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ABORT),
            Some("No se pudo adquirir el bloqueo de BD".to_string()),
        )
    })?;
    conn.execute(
        "INSERT INTO usuarios (id, username, nombre_visible, correo_normalizado, correo_original, password_hash, creado_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            usuario.id,
            usuario.username,
            usuario.nombre_visible,
            usuario.correo_normalizado,
            usuario.correo_original,
            usuario.password_hash,
            usuario.creado_en
        ],
    )?;
    Ok(())
}

pub fn buscar_por_username(pool: &DbPool, username: &str) -> Result<Option<UsuarioDb>> {
    let conn = pool.lock().map_err(|_| {
        rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ABORT),
            Some("No se pudo adquirir el bloqueo de BD".to_string()),
        )
    })?;
    let mut stmt = conn.prepare(
        "SELECT id, username, nombre_visible, correo_normalizado, correo_original, password_hash, creado_en
         FROM usuarios WHERE username = ?1 COLLATE NOCASE",
    )?;

    stmt.query_row(params![username], mapear_fila_usuario)
        .optional()
}

pub fn buscar_por_correo(pool: &DbPool, correo_normalizado: &str) -> Result<Option<UsuarioDb>> {
    let conn = pool.lock().map_err(|_| {
        rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ABORT),
            Some("No se pudo adquirir el bloqueo de BD".to_string()),
        )
    })?;
    let mut stmt = conn.prepare(
        "SELECT id, username, nombre_visible, correo_normalizado, correo_original, password_hash, creado_en
         FROM usuarios WHERE correo_normalizado = ?1",
    )?;

    stmt.query_row(params![correo_normalizado], mapear_fila_usuario)
        .optional()
}

pub fn buscar_por_id(pool: &DbPool, id: &str) -> Result<Option<UsuarioDb>> {
    let conn = pool.lock().map_err(|_| {
        rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ABORT),
            Some("No se pudo adquirir el bloqueo de BD".to_string()),
        )
    })?;
    let mut stmt = conn.prepare(
        "SELECT id, username, nombre_visible, correo_normalizado, correo_original, password_hash, creado_en
         FROM usuarios WHERE id = ?1",
    )?;

    stmt.query_row(params![id], mapear_fila_usuario).optional()
}

/// Búsqueda exacta de usuario que NO expone el correo electrónico (RF-SOC-04).
pub fn buscar_perfil_publico_por_username(
    pool: &DbPool,
    username: &str,
) -> Result<Option<UsuarioPerfilPublicoDto>, ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, username, nombre_visible FROM usuarios WHERE username = ?1 COLLATE NOCASE",
        )
        .map_err(|_| ApiError::interno())?;

    let resultado = stmt
        .query_row(params![username], |row| {
            Ok(UsuarioPerfilPublicoDto {
                id: row.get(0)?,
                username: row.get(1)?,
                nombre_visible: row.get(2)?,
            })
        })
        .optional()
        .map_err(|_| ApiError::interno())?;

    Ok(resultado)
}

fn mapear_fila_usuario(row: &rusqlite::Row) -> Result<UsuarioDb> {
    Ok(UsuarioDb {
        id: row.get(0)?,
        username: row.get(1)?,
        nombre_visible: row.get(2)?,
        correo_normalizado: row.get(3)?,
        correo_original: row.get(4)?,
        password_hash: row.get(5)?,
        creado_en: row.get(6)?,
    })
}

// =========================================================================
// Consultas de Amistades (RF-SOC-04, RF-SOC-05, RF-SOC-06, INV-10)
// =========================================================================

pub fn consultar_estado_amistad(
    pool: &DbPool,
    u1_id: &str,
    u2_id: &str,
) -> Result<Option<(String, String)>, ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, estado FROM amistades
             WHERE ((usuario_emisor_id = ?1 AND usuario_receptor_id = ?2)
                OR (usuario_emisor_id = ?2 AND usuario_receptor_id = ?1))
               AND estado IN ('PENDIENTE', 'ACEPTADA')
             LIMIT 1",
        )
        .map_err(|_| ApiError::interno())?;

    let row = stmt
        .query_row(params![u1_id, u2_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .optional()
        .map_err(|_| ApiError::interno())?;

    Ok(row)
}

pub fn son_amigos_confirmados(pool: &DbPool, u1_id: &str, u2_id: &str) -> Result<bool, ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;
    let mut stmt = conn
        .prepare(
            "SELECT COUNT(*) FROM amistades
             WHERE ((usuario_emisor_id = ?1 AND usuario_receptor_id = ?2)
                OR (usuario_emisor_id = ?2 AND usuario_receptor_id = ?1))
               AND estado = 'ACEPTADA'",
        )
        .map_err(|_| ApiError::interno())?;

    let count: i64 = stmt
        .query_row(params![u1_id, u2_id], |r| r.get(0))
        .map_err(|_| ApiError::interno())?;

    Ok(count > 0)
}

pub fn crear_invitacion_amistad(
    pool: &DbPool,
    emisor_id: &str,
    receptor_id: &str,
) -> Result<AmistadResponseDto, ApiError> {
    if emisor_id == receptor_id {
        return Err(ApiError::bad_request(
            "No puedes enviarte una invitación a ti mismo",
        ));
    }

    let mut conn = pool.lock().map_err(|_| ApiError::interno())?;
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|_| ApiError::interno())?;

    for (usuario_id, es_emisor) in [(emisor_id, true), (receptor_id, false)] {
        let existe: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM usuarios WHERE id = ?1)",
                params![usuario_id],
                |fila| fila.get(0),
            )
            .map_err(|_| ApiError::interno())?;

        if !existe {
            return Err(if es_emisor {
                ApiError::no_autorizado()
            } else {
                ApiError::no_encontrado("Usuario no encontrado")
            });
        }
    }

    let estado: Option<String> = tx
        .query_row(
            "SELECT estado FROM amistades
         WHERE ((usuario_emisor_id = ?1 AND usuario_receptor_id = ?2)
             OR (usuario_emisor_id = ?2 AND usuario_receptor_id = ?1))
           AND estado IN ('PENDIENTE', 'ACEPTADA')
         ORDER BY CASE estado WHEN 'ACEPTADA' THEN 0 ELSE 1 END
         LIMIT 1",
            params![emisor_id, receptor_id],
            |fila| fila.get(0),
        )
        .optional()
        .map_err(|_| ApiError::interno())?;

    if let Some(estado) = estado {
        return Err(ApiError::conflicto(if estado == "ACEPTADA" {
            "Ya son amigos"
        } else {
            "Ya existe una invitación pendiente"
        }));
    }

    let amistad_id = Uuid::new_v4().to_string();
    let ahora = Utc::now().to_rfc3339();

    tx.execute(
        "INSERT INTO amistades
         (id, usuario_emisor_id, usuario_receptor_id,
          estado, creado_en, respondido_en)
         VALUES (?1, ?2, ?3, 'PENDIENTE', ?4, NULL)",
        params![amistad_id, emisor_id, receptor_id, ahora],
    )
    .map_err(|_| ApiError::interno())?;

    tx.commit().map_err(|_| ApiError::interno())?;

    Ok(AmistadResponseDto {
        id: amistad_id,
        usuario_emisor_id: emisor_id.to_string(),
        usuario_receptor_id: receptor_id.to_string(),
        estado: "PENDIENTE".to_string(),
        creado_en: ahora,
        respondido_en: None,
    })
}

pub fn obtener_amistad_por_id(pool: &DbPool, id: &str) -> Result<Option<AmistadDb>, ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, usuario_emisor_id, usuario_receptor_id, estado, creado_en, respondido_en
             FROM amistades WHERE id = ?1",
        )
        .map_err(|_| ApiError::interno())?;

    let amistad = stmt
        .query_row(params![id], |r| {
            Ok(AmistadDb {
                id: r.get(0)?,
                usuario_emisor_id: r.get(1)?,
                usuario_receptor_id: r.get(2)?,
                estado: r.get(3)?,
                creado_en: r.get(4)?,
                respondido_en: r.get(5)?,
            })
        })
        .optional()
        .map_err(|_| ApiError::interno())?;

    Ok(amistad)
}

pub fn responder_invitacion_amistad(
    pool: &DbPool,
    id: &str,
    aceptar: bool,
) -> Result<AmistadResponseDto, ApiError> {
    responder_amistad_en_transaccion(pool, id, aceptar, None)
}

pub fn responder_amistad_autorizada(
    pool: &DbPool,
    id: &str,
    aceptar: bool,
    receptor_id: &str,
) -> Result<AmistadResponseDto, ApiError> {
    responder_amistad_en_transaccion(pool, id, aceptar, Some(receptor_id))
}

fn responder_amistad_en_transaccion(
    pool: &DbPool,
    id: &str,
    aceptar: bool,
    receptor_id: Option<&str>,
) -> Result<AmistadResponseDto, ApiError> {
    let mut conn = pool.lock().map_err(|_| ApiError::interno())?;
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|_| ApiError::interno())?;

    let invitacion = tx
        .query_row(
            "SELECT id, usuario_emisor_id, usuario_receptor_id,
                estado, creado_en, respondido_en
         FROM amistades WHERE id = ?1",
            params![id],
            |fila| {
                Ok(AmistadDb {
                    id: fila.get(0)?,
                    usuario_emisor_id: fila.get(1)?,
                    usuario_receptor_id: fila.get(2)?,
                    estado: fila.get(3)?,
                    creado_en: fila.get(4)?,
                    respondido_en: fila.get(5)?,
                })
            },
        )
        .optional()
        .map_err(|_| ApiError::interno())?
        .ok_or_else(|| ApiError::no_encontrado("Invitación no encontrada"))?;

    if let Some(receptor_id) = receptor_id {
        if invitacion.usuario_receptor_id != receptor_id {
            return Err(ApiError::prohibido(
                "Solo el destinatario puede responder esta invitación",
            ));
        }
    }

    if invitacion.estado != "PENDIENTE" {
        return Err(ApiError::conflicto(
            "La invitación ya fue respondida anteriormente",
        ));
    }

    let estado = if aceptar { "ACEPTADA" } else { "RECHAZADA" };
    let ahora = Utc::now().to_rfc3339();
    let modificadas = tx
        .execute(
            "UPDATE amistades SET estado = ?1, respondido_en = ?2
         WHERE id = ?3 AND estado = 'PENDIENTE'",
            params![estado, ahora, id],
        )
        .map_err(|_| ApiError::interno())?;

    if modificadas != 1 {
        return Err(ApiError::conflicto(
            "La invitación ya fue respondida anteriormente",
        ));
    }

    tx.commit().map_err(|_| ApiError::interno())?;

    Ok(AmistadResponseDto {
        id: invitacion.id,
        usuario_emisor_id: invitacion.usuario_emisor_id,
        usuario_receptor_id: invitacion.usuario_receptor_id,
        estado: estado.to_string(),
        creado_en: invitacion.creado_en,
        respondido_en: Some(ahora),
    })
}

pub fn eliminar_amistad_fisica(pool: &DbPool, id: &str) -> Result<(), ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;
    conn.execute("DELETE FROM amistades WHERE id = ?1", params![id])
        .map_err(|_| ApiError::interno())?;
    Ok(())
}

pub fn listar_amistades_usuario(
    pool: &DbPool,
    user_id: &str,
) -> Result<ListadoAmistadesResponseDto, ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;

    // 1. Amigos confirmados (estado = 'ACEPTADA')
    let mut stmt_amigos = conn
        .prepare(
            "SELECT a.id, u.id, u.username, u.nombre_visible, a.respondido_en
             FROM amistades a
             JOIN usuarios u ON (CASE WHEN a.usuario_emisor_id = ?1 THEN a.usuario_receptor_id ELSE a.usuario_emisor_id END) = u.id
             WHERE (a.usuario_emisor_id = ?1 OR a.usuario_receptor_id = ?1)
               AND a.estado = 'ACEPTADA'
             ORDER BY u.nombre_visible ASC",
        )
        .map_err(|_| ApiError::interno())?;

    let amigos = stmt_amigos
        .query_map(params![user_id], |r| {
            Ok(AmigoItemDto {
                amistad_id: r.get(0)?,
                usuario_id: r.get(1)?,
                username: r.get(2)?,
                nombre_visible: r.get(3)?,
                desde: r.get::<_, Option<String>>(4)?.unwrap_or_default(),
            })
        })
        .map_err(|_| ApiError::interno())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ApiError::interno())?;

    // 2. Invitaciones recibidas pendientes
    let mut stmt_recibidas = conn
        .prepare(
            "SELECT a.id, u.id, u.username, u.nombre_visible, a.creado_en
             FROM amistades a
             JOIN usuarios u ON a.usuario_emisor_id = u.id
             WHERE a.usuario_receptor_id = ?1 AND a.estado = 'PENDIENTE'
             ORDER BY a.creado_en DESC",
        )
        .map_err(|_| ApiError::interno())?;

    let invitaciones_recibidas = stmt_recibidas
        .query_map(params![user_id], |r| {
            Ok(InvitacionAmistadItemDto {
                amistad_id: r.get(0)?,
                usuario_id: r.get(1)?,
                username: r.get(2)?,
                nombre_visible: r.get(3)?,
                fecha: r.get(4)?,
            })
        })
        .map_err(|_| ApiError::interno())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ApiError::interno())?;

    // 3. Invitaciones enviadas pendientes
    let mut stmt_enviadas = conn
        .prepare(
            "SELECT a.id, u.id, u.username, u.nombre_visible, a.creado_en
             FROM amistades a
             JOIN usuarios u ON a.usuario_receptor_id = u.id
             WHERE a.usuario_emisor_id = ?1 AND a.estado = 'PENDIENTE'
             ORDER BY a.creado_en DESC",
        )
        .map_err(|_| ApiError::interno())?;

    let invitaciones_enviadas = stmt_enviadas
        .query_map(params![user_id], |r| {
            Ok(InvitacionAmistadItemDto {
                amistad_id: r.get(0)?,
                usuario_id: r.get(1)?,
                username: r.get(2)?,
                nombre_visible: r.get(3)?,
                fecha: r.get(4)?,
            })
        })
        .map_err(|_| ApiError::interno())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ApiError::interno())?;

    Ok(ListadoAmistadesResponseDto {
        amigos,
        invitaciones_recibidas,
        invitaciones_enviadas,
    })
}

// =========================================================================
// Consultas de Grupos, Membresías y Ofuscación 404 (INV-17, ESC-08, RNF-07)
// =========================================================================

/// Verifica si un usuario es miembro activo con estado 'ACEPTADO' del grupo.
///
/// ESC-08 y RNF-07: Si el grupo no existe O el usuario no es miembro activo (no es miembro
/// o su invitación está aún pendiente), responde exactamente con `ApiError::no_encontrado`.
/// De esta forma se garantiza que no se revele la existencia del grupo a usuarios no autorizados.
pub fn verificar_miembro_activo(
    pool: &DbPool,
    grupo_id: &str,
    usuario_id: &str,
) -> Result<RolMiembro, ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;

    // Comprobamos primero si el grupo existe físicamente
    let grupo_existe: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM grupos WHERE id = ?1",
            params![grupo_id],
            |r| r.get::<_, i64>(0),
        )
        .map(|c| c > 0)
        .map_err(|_| ApiError::interno())?;

    if !grupo_existe {
        return Err(ApiError::no_encontrado("Grupo no encontrado"));
    }

    // Comprobamos si el usuario es miembro ACEPTADO
    let mut stmt = conn
        .prepare(
            "SELECT rol FROM grupo_miembros WHERE grupo_id = ?1 AND usuario_id = ?2 AND estado = 'ACEPTADO'",
        )
        .map_err(|_| ApiError::interno())?;

    let rol_str = stmt
        .query_row(params![grupo_id, usuario_id], |r| r.get::<_, String>(0))
        .optional()
        .map_err(|_| ApiError::interno())?;

    match rol_str {
        Some(rol) => match rol.as_str() {
            "ADMIN" => Ok(RolMiembro::Admin),
            "MIEMBRO" => Ok(RolMiembro::Miembro),
            _ => Err(ApiError::interno()),
        },
        // Si no es miembro o su invitación está pendiente, devuelve el MISMO 404 uniforme (ESC-08)
        None => Err(ApiError::no_encontrado("Grupo no encontrado")),
    }
}

/// Crea un grupo de forma transaccional e inserta al creador como miembro ADMIN y ACEPTADO (RF-COM-01).
pub fn crear_grupo_con_admin(
    pool: &DbPool,
    nombre: &str,
    descripcion: Option<&str>,
    moneda: &str,
    actividad: Option<&str>,
    admin_id: &str,
) -> Result<GrupoResponseDto, ApiError> {
    crear_grupo_con_precision(pool, nombre, descripcion, moneda, actividad, admin_id, 2)
}

pub fn crear_grupo_con_precision(
    pool: &DbPool,
    nombre: &str,
    descripcion: Option<&str>,
    moneda: &str,
    actividad: Option<&str>,
    admin_id: &str,
    decimales: u32,
) -> Result<GrupoResponseDto, ApiError> {
    if !(2..=8).contains(&decimales) {
        return Err(ApiError::validacion(
            "La precisión debe estar entre 2 y 8 decimales",
            "decimales",
        ));
    }
    let mut conn = pool.lock().map_err(|_| ApiError::interno())?;
    let grupo_id = Uuid::new_v4().to_string();
    let ahora = Utc::now().to_rfc3339();
    let miembro_id = Uuid::new_v4().to_string();

    let tx = conn.transaction().map_err(|_| ApiError::interno())?;

    tx.execute(
        "INSERT INTO grupos (id, nombre, descripcion, moneda, actividad, creado_por, creado_en, decimales)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            grupo_id,
            nombre,
            descripcion,
            moneda,
            actividad,
            admin_id,
            ahora,
            decimales
        ],
    )
    .map_err(|_| ApiError::interno())?;

    tx.execute(
        "INSERT INTO grupo_miembros (id, grupo_id, usuario_id, rol, estado, creado_en, respondido_en)
         VALUES (?1, ?2, ?3, 'ADMIN', 'ACEPTADO', ?4, ?4)",
        params![miembro_id, grupo_id, admin_id, ahora],
    )
    .map_err(|_| ApiError::interno())?;

    tx.commit().map_err(|_| ApiError::interno())?;

    Ok(GrupoResponseDto {
        id: grupo_id,
        nombre: nombre.to_string(),
        descripcion: descripcion.map(str::to_string),
        moneda: moneda.to_string(),
        decimales,
        actividad: actividad.map(str::to_string),
        creado_por: admin_id.to_string(),
        creado_en: ahora,
        cantidad_miembros: 1,
        cantidad_gastos: 0,
    })
}

pub fn listar_grupos_usuario(
    pool: &DbPool,
    user_id: &str,
) -> Result<ListadoMisGruposResponseDto, ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;

    // 1. Grupos donde es miembro ACEPTADO
    let mut stmt_grupos = conn
        .prepare(
            "SELECT g.id, g.nombre, g.descripcion, g.moneda, g.actividad, g.creado_por, g.creado_en,
                    (SELECT COUNT(*) FROM grupo_miembros gm2 WHERE gm2.grupo_id = g.id AND gm2.estado = 'ACEPTADO') AS cantidad_miembros,
                    (SELECT COUNT(*) FROM grupo_gastos gg WHERE gg.grupo_id = g.id) AS cantidad_gastos, g.decimales
             FROM grupos g
             JOIN grupo_miembros gm ON g.id = gm.grupo_id
             WHERE gm.usuario_id = ?1 AND gm.estado = 'ACEPTADO'
             ORDER BY g.creado_en DESC",
        )
        .map_err(|_| ApiError::interno())?;

    let grupos = stmt_grupos
        .query_map(params![user_id], |r| {
            Ok(GrupoResponseDto {
                id: r.get(0)?,
                nombre: r.get(1)?,
                descripcion: r.get(2)?,
                moneda: r.get(3)?,
                decimales: r.get(9)?,
                actividad: r.get(4)?,
                creado_por: r.get(5)?,
                creado_en: r.get(6)?,
                cantidad_miembros: r.get::<_, u32>(7)?,
                cantidad_gastos: r.get::<_, u32>(8)?,
            })
        })
        .map_err(|_| ApiError::interno())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ApiError::interno())?;

    // 2. Invitaciones pendientes recibidas (con info del invitador)
    let mut stmt_invs = conn
        .prepare(
            "SELECT g.id, g.nombre, g.moneda, g.actividad, gm.creado_en,
                    u_inv.username AS invitado_por_username, u_inv.nombre_visible AS invitado_por_nombre
             FROM grupos g
             JOIN grupo_miembros gm ON g.id = gm.grupo_id
             JOIN usuarios u_inv ON g.creado_por = u_inv.id
             WHERE gm.usuario_id = ?1 AND gm.estado = 'PENDIENTE'
             ORDER BY gm.creado_en DESC",
        )
        .map_err(|_| ApiError::interno())?;

    let invitaciones_pendientes = stmt_invs
        .query_map(params![user_id], |r| {
            Ok(InvitacionGrupoItemDto {
                grupo_id: r.get(0)?,
                nombre_grupo: r.get(1)?,
                moneda: r.get(2)?,
                actividad: r.get(3)?,
                invitado_en: r.get(4)?,
                invitado_por_username: r.get(5)?,
                invitado_por_nombre: r.get(6)?,
            })
        })
        .map_err(|_| ApiError::interno())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ApiError::interno())?;

    Ok(ListadoMisGruposResponseDto {
        grupos,
        invitaciones_pendientes,
    })
}

pub fn invitar_miembro_a_grupo(
    pool: &DbPool,
    grupo_id: &str,
    invitado_id: &str,
) -> Result<MiembroGrupoResponseDto, ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;

    // Verifica si ya existe membresía activa o pendiente
    let existe: Option<String> = conn
        .query_row(
            "SELECT estado FROM grupo_miembros WHERE grupo_id = ?1 AND usuario_id = ?2",
            params![grupo_id, invitado_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|_| ApiError::interno())?;

    if let Some(estado) = existe {
        if estado == "ACEPTADO" {
            return Err(ApiError::conflicto(
                "El usuario ya es miembro de este grupo",
            ));
        } else if estado == "PENDIENTE" {
            return Err(ApiError::conflicto(
                "Ya existe una invitación pendiente para este usuario",
            ));
        }
    }

    let miembro_id = Uuid::new_v4().to_string();
    let ahora = Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO grupo_miembros (id, grupo_id, usuario_id, rol, estado, creado_en, respondido_en)
         VALUES (?1, ?2, ?3, 'MIEMBRO', 'PENDIENTE', ?4, NULL)
         ON CONFLICT(grupo_id, usuario_id) DO UPDATE SET estado = 'PENDIENTE', creado_en = ?4, respondido_en = NULL",
        params![miembro_id, grupo_id, invitado_id, ahora],
    )
    .map_err(|_| ApiError::interno())?;

    let mut stmt = conn
        .prepare(
            "SELECT gm.id, gm.grupo_id, gm.usuario_id, u.username, u.nombre_visible, gm.rol, gm.estado
             FROM grupo_miembros gm
             JOIN usuarios u ON gm.usuario_id = u.id
             WHERE gm.grupo_id = ?1 AND gm.usuario_id = ?2",
        )
        .map_err(|_| ApiError::interno())?;

    let dto = stmt
        .query_row(params![grupo_id, invitado_id], |r| {
            Ok(MiembroGrupoResponseDto {
                id: r.get(0)?,
                grupo_id: r.get(1)?,
                usuario_id: r.get(2)?,
                username: r.get(3)?,
                nombre_visible: r.get(4)?,
                rol: r.get(5)?,
                estado: r.get(6)?,
            })
        })
        .map_err(|_| ApiError::interno())?;

    Ok(dto)
}

pub fn responder_invitacion_grupo(
    pool: &DbPool,
    grupo_id: &str,
    user_id: &str,
    aceptar: bool,
) -> Result<MiembroGrupoResponseDto, ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;

    // Verifica que exista invitación pendiente
    let estado_actual: Option<String> = conn
        .query_row(
            "SELECT estado FROM grupo_miembros WHERE grupo_id = ?1 AND usuario_id = ?2",
            params![grupo_id, user_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|_| ApiError::interno())?;

    let Some(estado) = estado_actual else {
        return Err(ApiError::no_encontrado(
            "No tienes invitaciones pendientes en este grupo",
        ));
    };

    if estado != "PENDIENTE" {
        return Err(ApiError::conflicto(
            "La invitación ya fue respondida anteriormente",
        ));
    }

    let nuevo_estado = if aceptar { "ACEPTADO" } else { "RECHAZADO" };
    let ahora = Utc::now().to_rfc3339();

    conn.execute(
        "UPDATE grupo_miembros SET estado = ?1, respondido_en = ?2 WHERE grupo_id = ?3 AND usuario_id = ?4",
        params![nuevo_estado, ahora, grupo_id, user_id],
    )
    .map_err(|_| ApiError::interno())?;

    let mut stmt = conn
        .prepare(
            "SELECT gm.id, gm.grupo_id, gm.usuario_id, u.username, u.nombre_visible, gm.rol, gm.estado
             FROM grupo_miembros gm
             JOIN usuarios u ON gm.usuario_id = u.id
             WHERE gm.grupo_id = ?1 AND gm.usuario_id = ?2",
        )
        .map_err(|_| ApiError::interno())?;

    let dto = stmt
        .query_row(params![grupo_id, user_id], |r| {
            Ok(MiembroGrupoResponseDto {
                id: r.get(0)?,
                grupo_id: r.get(1)?,
                usuario_id: r.get(2)?,
                username: r.get(3)?,
                nombre_visible: r.get(4)?,
                rol: r.get(5)?,
                estado: r.get(6)?,
            })
        })
        .map_err(|_| ApiError::interno())?;

    Ok(dto)
}

// =========================================================================
// Inserción Atómica y Consulta de Gastos y Balances (RF-COM-04, 05, 08, INV-08)
// =========================================================================

pub struct GuardarGastoParams<'a> {
    pub grupo_id: &'a str,
    pub concepto: &'a str,
    pub monto: Decimal,
    pub fecha: &'a str,
    pub pagado_por: &'a str,
    pub regla: ReglaDivision,
    pub cuotas: &'a [division::CuotaParticipante],
}

/// Inserta un gasto y sus cuotas atómicamente bajo una transacción SQLite.
pub fn insertar_gasto_con_divisiones(
    pool: &DbPool,
    params: GuardarGastoParams<'_>,
) -> Result<GastoResponseDto, ApiError> {
    insertar_gasto_idempotente(pool, params, None).map(|(_, gasto)| gasto)
}

/// Comprueba la clave y guarda gasto, cuotas, cambios y respuesta
/// dentro de una misma transacción. El booleano indica si es nuevo.
pub fn insertar_gasto_idempotente(
    pool: &DbPool,
    params: GuardarGastoParams<'_>,
    idempotencia: Option<(&str, &str, &str, &str)>,
) -> Result<(bool, GastoResponseDto), ApiError> {
    let mut conn = pool.lock().map_err(|_| ApiError::interno())?;
    let gasto_id = Uuid::new_v4().to_string();
    let ahora = Utc::now().to_rfc3339();
    let regla_str = match params.regla {
        ReglaDivision::PartesIguales => "PARTES_IGUALES",
        ReglaDivision::Porcentajes => "PORCENTAJES",
        ReglaDivision::MontosFijos => "MONTOS_FIJOS",
    };

    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|_| ApiError::interno())?;

    if let Some((clave, usuario_id, ruta, request_hash)) = idempotencia {
        let previo: Option<(String, String, String)> = tx
            .query_row(
                "SELECT ruta, request_hash, response_body
                 FROM idempotencia_claves
                 WHERE clave = ?1 AND usuario_id = ?2 AND ruta = ?3",
                params![clave, usuario_id, ruta],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(|_| ApiError::interno())?;

        if let Some((ruta_previa, hash_previo, cuerpo)) = previo {
            if ruta_previa != ruta || hash_previo != request_hash {
                return Err(ApiError::conflicto(
                    "Idempotency-Key ya fue utilizada para otra solicitud",
                ));
            }
            let gasto = serde_json::from_str(&cuerpo).map_err(|_| ApiError::interno())?;
            return Ok((false, gasto));
        }
    }

    tx.execute(
        "INSERT INTO grupo_gastos (id, grupo_id, concepto, monto, fecha, pagado_por, regla, creado_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            gasto_id,
            params.grupo_id,
            params.concepto,
            params.monto.to_string(),
            params.fecha,
            params.pagado_por,
            regla_str,
            ahora
        ],
    )
    .map_err(|_| ApiError::interno())?;

    let (_grupo_nombre, grupo_moneda): (String, String) = tx
        .query_row(
            "SELECT nombre, moneda FROM grupos WHERE id = ?1",
            params![params.grupo_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|_| ApiError::interno())?;

    let mut divisiones_dto = Vec::with_capacity(params.cuotas.len());

    for cuota in params.cuotas {
        let division_id = Uuid::new_v4().to_string();
        let pct_str = cuota.porcentaje.map(|p| p.to_string());
        tx.execute(
            "INSERT INTO grupo_gasto_divisiones (id, gasto_id, usuario_id, monto_cuota, porcentaje, incluye_redondeo)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                division_id,
                gasto_id,
                cuota.usuario_id,
                cuota.monto.to_string(),
                pct_str,
                if cuota.incluye_redondeo { 1 } else { 0 }
            ],
        )
        .map_err(|_| ApiError::interno())?;

        // Emisión atómica de cambio al stream del participante (ADR-15, INV-17)
        let proxima_posicion: i64 = tx
            .query_row(
                "SELECT COALESCE(MAX(posicion), 0) + 1 FROM usuario_cambios WHERE usuario_id = ?1",
                params![cuota.usuario_id],
                |row| row.get(0),
            )
            .map_err(|_| ApiError::interno())?;

        let cambio_id = Uuid::new_v4().to_string();
        tx.execute(
            "INSERT INTO usuario_cambios (
                id, usuario_id, posicion, grupo_id, gasto_id, concepto, monto_cuota, moneda, fecha, incluye_redondeo, creado_en
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                cambio_id,
                cuota.usuario_id,
                proxima_posicion,
                params.grupo_id,
                gasto_id,
                params.concepto,
                cuota.monto.to_string(),
                grupo_moneda,
                params.fecha,
                if cuota.incluye_redondeo { 1 } else { 0 },
                ahora
            ],
        )
        .map_err(|_| ApiError::interno())?;

        divisiones_dto.push(GastoDivisionItemDto {
            usuario_id: cuota.usuario_id.clone(),
            username: cuota.username.clone(),
            monto: cuota.monto,
            porcentaje: cuota.porcentaje,
            incluye_redondeo: cuota.incluye_redondeo,
        });
    }

    let gasto = GastoResponseDto {
        id: gasto_id,
        grupo_id: params.grupo_id.to_string(),
        concepto: params.concepto.to_string(),
        monto: params.monto,
        fecha: params.fecha.to_string(),
        pagado_por: params.pagado_por.to_string(),
        regla: params.regla,
        divisiones: divisiones_dto,
        creado_en: ahora,
    };

    if let Some((clave, usuario_id, ruta, request_hash)) = idempotencia {
        let cuerpo = serde_json::to_string(&gasto).map_err(|_| ApiError::interno())?;
        tx.execute(
            "INSERT INTO idempotencia_claves
             (clave, usuario_id, ruta, request_hash,
              response_status, response_body, creado_en)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                clave,
                usuario_id,
                ruta,
                request_hash,
                201,
                cuerpo,
                gasto.creado_en
            ],
        )
        .map_err(|_| ApiError::interno())?;
    }

    tx.commit().map_err(|_| ApiError::interno())?;
    Ok((true, gasto))
}
/// Consulta el detalle completo de un grupo con sus miembros, historial de gastos y balances.
pub fn obtener_detalle_grupo_con_balances(
    pool: &DbPool,
    grupo_id: &str,
) -> Result<GrupoDetalleResponseDto, ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;

    // 1. Datos básicos del grupo
    let grupo = conn
        .query_row(
            "SELECT g.id, g.nombre, g.descripcion, g.moneda, g.actividad, g.creado_por, g.creado_en,
                    (SELECT COUNT(*) FROM grupo_miembros gm2 WHERE gm2.grupo_id = g.id AND gm2.estado = 'ACEPTADO') AS cantidad_miembros,
                    (SELECT COUNT(*) FROM grupo_gastos gg WHERE gg.grupo_id = g.id) AS cantidad_gastos, g.decimales
             FROM grupos g WHERE g.id = ?1",
            params![grupo_id],
            |r| {
                Ok(GrupoResponseDto {
                    id: r.get(0)?,
                    nombre: r.get(1)?,
                    descripcion: r.get(2)?,
                    moneda: r.get(3)?,
                decimales: r.get(9)?,
                    actividad: r.get(4)?,
                    creado_por: r.get(5)?,
                    creado_en: r.get(6)?,
                    cantidad_miembros: r.get::<_, u32>(7)?,
                    cantidad_gastos: r.get::<_, u32>(8)?,
                })
            },
        )
        .optional()
        .map_err(|_| ApiError::interno())?
        .ok_or_else(|| ApiError::no_encontrado("Grupo no encontrado"))?;

    // 2. Miembros aceptados
    let mut stmt_miembros = conn
        .prepare(
            "SELECT gm.id, gm.grupo_id, gm.usuario_id, u.username, u.nombre_visible, gm.rol, gm.estado
             FROM grupo_miembros gm
             JOIN usuarios u ON gm.usuario_id = u.id
             WHERE gm.grupo_id = ?1 AND gm.estado = 'ACEPTADO'
             ORDER BY u.nombre_visible ASC",
        )
        .map_err(|_| ApiError::interno())?;

    let miembros = stmt_miembros
        .query_map(params![grupo_id], |r| {
            Ok(MiembroGrupoResponseDto {
                id: r.get(0)?,
                grupo_id: r.get(1)?,
                usuario_id: r.get(2)?,
                username: r.get(3)?,
                nombre_visible: r.get(4)?,
                rol: r.get(5)?,
                estado: r.get(6)?,
            })
        })
        .map_err(|_| ApiError::interno())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ApiError::interno())?;

    // 3. Gastos del grupo
    let mut stmt_gastos = conn
        .prepare(
            "SELECT id, grupo_id, concepto, monto, fecha, pagado_por, regla, creado_en
             FROM grupo_gastos WHERE grupo_id = ?1
             ORDER BY fecha DESC, creado_en DESC",
        )
        .map_err(|_| ApiError::interno())?;

    let gastos_raw = stmt_gastos
        .query_map(params![grupo_id], |r| {
            let monto_str: String = r.get(3)?;
            let regla_str: String = r.get(6)?;
            let regla = match regla_str.as_str() {
                "PORCENTAJES" => ReglaDivision::Porcentajes,
                "MONTOS_FIJOS" => ReglaDivision::MontosFijos,
                "PARTES_IGUALES" => ReglaDivision::PartesIguales,
                _ => {
                    return Err(rusqlite::Error::FromSqlConversionFailure(
                        6,
                        rusqlite::types::Type::Text,
                        Box::new(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "Regla de división desconocida",
                        )),
                    ))
                }
            };

            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                monto_str.parse::<Decimal>().map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        3,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                regla,
                r.get::<_, String>(7)?,
            ))
        })
        .map_err(|_| ApiError::interno())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ApiError::interno())?;

    let mut gastos = Vec::with_capacity(gastos_raw.len());
    let mut gastos_para_balance = Vec::with_capacity(gastos_raw.len());

    let mut stmt_divs = conn
        .prepare(
            "SELECT d.usuario_id, u.username, d.monto_cuota, d.porcentaje,
                d.incluye_redondeo, d.gasto_id
         FROM grupo_gasto_divisiones d
         JOIN usuarios u ON d.usuario_id = u.id
         JOIN grupo_gastos g ON d.gasto_id = g.id
         WHERE g.grupo_id = ?1
         ORDER BY d.gasto_id, LOWER(u.username), d.usuario_id",
        )
        .map_err(|_| ApiError::interno())?;
    let filas_divisiones = stmt_divs
        .query_map(params![grupo_id], |r| {
            let m_str: String = r.get(2)?;
            let pct_str: Option<String> = r.get(3)?;
            let redondeo_int: i64 = r.get(4)?;

            let division = GastoDivisionItemDto {
                usuario_id: r.get(0)?,
                username: r.get(1)?,
                monto: m_str.parse::<Decimal>().map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        2,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?,
                porcentaje: pct_str
                    .map(|porcentaje| {
                        porcentaje.parse::<Decimal>().map_err(|error| {
                            rusqlite::Error::FromSqlConversionFailure(
                                3,
                                rusqlite::types::Type::Text,
                                Box::new(error),
                            )
                        })
                    })
                    .transpose()?,
                incluye_redondeo: redondeo_int == 1,
            };
            Ok((r.get::<_, String>(5)?, division))
        })
        .map_err(|_| ApiError::interno())?;
    let mut divisiones_por_gasto: std::collections::HashMap<String, Vec<GastoDivisionItemDto>> =
        std::collections::HashMap::new();
    for fila in filas_divisiones {
        let (gasto_id, division) = fila.map_err(|_| ApiError::interno())?;
        divisiones_por_gasto
            .entry(gasto_id)
            .or_default()
            .push(division);
    }

    for (g_id, g_grupo, concepto, monto, fecha, pagado_por, regla, creado_en) in gastos_raw {
        let divisiones = divisiones_por_gasto.remove(&g_id).unwrap_or_default();

        let cuotas_tuplas: Vec<(String, Decimal)> = divisiones
            .iter()
            .map(|d| (d.usuario_id.clone(), d.monto))
            .collect();

        gastos_para_balance.push(GastoParaBalance {
            pagado_por: pagado_por.clone(),
            monto,
            cuotas: cuotas_tuplas,
        });

        gastos.push(GastoResponseDto {
            id: g_id,
            grupo_id: g_grupo,
            concepto,
            monto,
            fecha,
            pagado_por,
            regla,
            divisiones,
            creado_en,
        });
    }

    // 4. Calcular balances garantizando suma cero (INV-08)
    let miembros_tuplas: Vec<(String, String)> = miembros
        .iter()
        .map(|m| (m.usuario_id.clone(), m.username.clone()))
        .collect();

    let balances_calc = division::calcular_balances(&miembros_tuplas, &gastos_para_balance)
        .map_err(|e| {
            ApiError::nuevo(
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                "ERROR_CALCULO",
                &e,
                None,
            )
        })?;

    let nombres: std::collections::HashMap<&str, &str> = miembros
        .iter()
        .map(|miembro| (miembro.usuario_id.as_str(), miembro.nombre_visible.as_str()))
        .collect();
    let balances: Vec<BalanceMiembroDto> = balances_calc
        .into_iter()
        .map(|b| {
            let nombre_visible = nombres
                .get(b.usuario_id.as_str())
                .map(|nombre| (*nombre).to_string())
                .unwrap_or_else(|| b.username.clone());

            BalanceMiembroDto {
                usuario_id: b.usuario_id,
                username: b.username,
                nombre_visible,
                pagado: b.pagado,
                le_corresponde: b.le_corresponde,
                balance: b.balance,
            }
        })
        .collect();

    // 5. Invitaciones pendientes (solo visible para miembros del grupo)
    let mut stmt_invs_pend = conn
        .prepare(
            "SELECT g.id, g.nombre, g.moneda, g.actividad, gm.creado_en,
                    u_inv.username AS invitado_por_username, u_inv.nombre_visible AS invitado_por_nombre
             FROM grupos g
             JOIN grupo_miembros gm ON g.id = gm.grupo_id
             JOIN usuarios u_inv ON g.creado_por = u_inv.id
             WHERE g.id = ?1 AND gm.estado = 'PENDIENTE'
             ORDER BY gm.creado_en DESC",
        )
        .map_err(|_| ApiError::interno())?;

    let invitaciones_pendientes = stmt_invs_pend
        .query_map(params![grupo_id], |r| {
            Ok(InvitacionGrupoItemDto {
                grupo_id: r.get(0)?,
                nombre_grupo: r.get(1)?,
                moneda: r.get(2)?,
                actividad: r.get(3)?,
                invitado_en: r.get(4)?,
                invitado_por_username: r.get(5)?,
                invitado_por_nombre: r.get(6)?,
            })
        })
        .map_err(|_| ApiError::interno())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ApiError::interno())?;

    Ok(GrupoDetalleResponseDto {
        grupo,
        miembros,
        gastos,
        balances,
        invitaciones_pendientes,
    })
}

// =========================================================================
// Consultas de Sincronización y Registro de Cambios (Entrega 7)
// =========================================================================

pub fn consultar_cambios_usuario(
    pool: &DbPool,
    usuario_id: &str,
    desde: i64,
    limite: usize,
) -> std::result::Result<(Vec<CambioEventoDto>, i64, bool), ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;

    // Solicitamos limite + 1 para comprobar si quedan_mas sin consultas adicionales
    if desde < 0 {
        return Err(ApiError::validacion(
            "El cursor no puede ser negativo",
            "desde",
        ));
    }
    let limite = limite.clamp(1, 100);
    let query_limit = i64::try_from(limite + 1).map_err(|_| ApiError::interno())?;
    let mut stmt = conn
        .prepare(
            "SELECT c.id, c.posicion, c.grupo_id, c.gasto_id,
                    COALESCE(gg.concepto, c.concepto) AS concepto,
                    c.monto_cuota, c.moneda, c.fecha, c.incluye_redondeo, c.creado_en,
                    COALESCE(g.nombre, 'Grupo') AS nombre_grupo
             FROM usuario_cambios c
             LEFT JOIN grupos g ON g.id = c.grupo_id
             LEFT JOIN grupo_gastos gg ON gg.id = c.gasto_id
             WHERE c.usuario_id = ?1 AND c.posicion > ?2
             ORDER BY c.posicion ASC
             LIMIT ?3",
        )
        .map_err(|_| ApiError::interno())?;

    let filas = stmt
        .query_map(params![usuario_id, desde, query_limit], |row| {
            let incluye_redondeo_int: i32 = row.get(8)?;
            let nombre_grupo: String = row.get(10)?;
            Ok(UsuarioCambioDb {
                id: row.get(0)?,
                usuario_id: usuario_id.to_string(),
                posicion: row.get(1)?,
                grupo_id: row.get(2)?,
                gasto_id: row.get(3)?,
                concepto: row.get(4)?,
                monto_cuota: row.get(5)?,
                moneda: row.get(6)?,
                fecha: row.get(7)?,
                incluye_redondeo: incluye_redondeo_int != 0,
                creado_en: row.get(9)?,
                nombre_grupo,
            })
        })
        .map_err(|_| ApiError::interno())?;

    let mut cambios_db = Vec::new();
    for fila in filas {
        cambios_db.push(fila.map_err(|_| ApiError::interno())?);
    }

    let quedan_mas = cambios_db.len() > limite;
    if quedan_mas {
        cambios_db.truncate(limite);
    }

    let nuevo_cursor = cambios_db.last().map(|c| c.posicion).unwrap_or(desde);

    let eventos = cambios_db
        .into_iter()
        .map(|c| {
            let monto = c
                .monto_cuota
                .parse::<Decimal>()
                .map_err(|_| ApiError::interno())?;
            Ok(CambioEventoDto {
                id: c.id,
                posicion: c.posicion,
                grupo_id: c.grupo_id,
                gasto_id: c.gasto_id,
                nombre_grupo: c.nombre_grupo,
                concepto: c.concepto,
                monto,
                moneda: c.moneda,
                fecha: c.fecha,
                incluye_redondeo: c.incluye_redondeo,
                creado_en: c.creado_en,
            })
        })
        .collect::<Result<Vec<_>, ApiError>>()?;

    Ok((eventos, nuevo_cursor, quedan_mas))
}

pub fn buscar_idempotencia_clave(
    pool: &DbPool,
    clave: &str,
    usuario_id: &str,
    ruta: &str,
) -> std::result::Result<Option<IdempotenciaClaveDb>, ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;
    let mut stmt = conn
        .prepare(
            "SELECT clave, usuario_id, ruta, request_hash, response_status, response_body, creado_en
             FROM idempotencia_claves
             WHERE clave = ?1 AND usuario_id = ?2 AND ruta = ?3",
        )
        .map_err(|_| ApiError::interno())?;

    stmt.query_row(params![clave, usuario_id, ruta], |row| {
        let status_int: i32 = row.get(4)?;
        Ok(IdempotenciaClaveDb {
            clave: row.get(0)?,
            usuario_id: row.get(1)?,
            ruta: row.get(2)?,
            request_hash: row.get(3)?,
            response_status: status_int as u16,
            response_body: row.get(5)?,
            creado_en: row.get(6)?,
        })
    })
    .optional()
    .map_err(|_| ApiError::interno())
}

pub fn guardar_idempotencia_clave(
    pool: &DbPool,
    registro: &IdempotenciaClaveDb,
) -> std::result::Result<(), ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;
    conn.execute(
        "INSERT INTO idempotencia_claves (clave, usuario_id, ruta, request_hash, response_status, response_body, creado_en)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            registro.clave,
            registro.usuario_id,
            registro.ruta,
            registro.request_hash,
            registro.response_status as i32,
            registro.response_body,
            registro.creado_en
        ],
    )
    .map_err(|_| ApiError::interno())?;
    Ok(())
}

pub fn obtener_precision_grupo(pool: &DbPool, grupo_id: &str) -> Result<u32, ApiError> {
    let conn = pool.lock().map_err(|_| ApiError::interno())?;
    let decimales: u32 = conn
        .query_row(
            "SELECT decimales FROM grupos WHERE id = ?1",
            params![grupo_id],
            |fila| fila.get(0),
        )
        .optional()
        .map_err(|_| ApiError::interno())?
        .ok_or_else(|| ApiError::no_encontrado("Grupo no encontrado"))?;

    if !(2..=8).contains(&decimales) {
        return Err(ApiError::interno());
    }
    Ok(decimales)
}
