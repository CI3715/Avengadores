//! Datos de grupos listos para la pantalla y vista previa de la división de un gasto (Entrega 6).
//!
//! - Convierte el detalle que envía el servidor en textos para mostrar: montos con formato local ("1.234,56"),
//!   balances con signo ("+36,66", "−48,33"), el porcentaje de cada parte y el largo de la barra de cada balance.
//!   Así la interfaz no formatea ni calcula dinero.
//! - `previsualizar_division` / `previsualizar_division_con_precision` calculan EN VIVO cuánto le toca a cada
//!   participante, con decimales exactos (RNF-08) y el mismo procedimiento que el servidor (INV-07, ESC-10):
//!   partes truncadas según la precisión del grupo (`2..=8` decimales) y el residuo repartido por unidad mínima
//!   (`10^-decimales`) en orden alfabético de nombre de usuario. Es solo una vista previa: al registrar, el servidor
//!   vuelve a validar y calcular, y lo que se guarda es lo del servidor (ver deuda registrada `D-007` en `docs/deuda-tecnica.md`).

use std::str::FromStr;

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::servicios_remotos::{GastoRemoto, GrupoDetalleRemoto, GrupoRemoto, ReglaDivision};

// ---------------------------------------------------------------------------
// Formato de montos y porcentajes
// ---------------------------------------------------------------------------

/// Monto con dos decimales, puntos de miles y coma decimal: 1234.5 → "1.234,50"; negativo con "−".
pub fn formatear_monto(valor: Decimal) -> String {
    formatear_monto_con_precision(valor, 2)
}

pub fn formatear_monto_con_precision(valor: Decimal, decimales: u32) -> String {
    let mut redondeado = valor.round_dp(decimales);
    redondeado.rescale(decimales);
    let negativo = redondeado.is_sign_negative() && !redondeado.is_zero();
    let texto = format!("{:.*}", decimales as usize, redondeado.abs());
    let (entero, fraccion) = texto.split_once('.').unwrap_or((texto.as_str(), "00"));

    let mut agrupado = String::new();
    for (i, cifra) in entero.chars().enumerate() {
        if i > 0 && (entero.len() - i) % 3 == 0 {
            agrupado.push('.');
        }
        agrupado.push(cifra);
    }
    format!(
        "{}{},{}",
        if negativo { "−" } else { "" },
        agrupado,
        fraccion
    )
}

/// Monto con signo delante: "+36,66", "−48,33" o "0,00".
pub fn formatear_con_signo(valor: Decimal) -> String {
    formatear_con_signo_con_precision(valor, 2)
}

pub fn formatear_con_signo_con_precision(valor: Decimal, decimales: u32) -> String {
    if valor > Decimal::ZERO {
        format!("+{}", formatear_monto_con_precision(valor, decimales))
    } else {
        formatear_monto_con_precision(valor, decimales)
    }
}

/// Porcentaje sin ceros de sobra y con coma decimal: 95 → "95", 33.330 → "33,33".
pub fn formatear_porcentaje(valor: Decimal) -> String {
    valor.normalize().to_string().replace('.', ",")
}

// ---------------------------------------------------------------------------
// Detalle del grupo para la pantalla
// ---------------------------------------------------------------------------

/// Miembro aceptado del grupo.
#[derive(Debug, Clone, Serialize)]
pub struct MiembroDto {
    pub usuario_id: String,
    pub username: String,
    pub nombre_visible: String,
    pub es_admin: bool,
}

/// Parte de un participante en un gasto.
#[derive(Debug, Clone, Serialize)]
pub struct DivisionDto {
    pub usuario_id: String,
    pub username: String,
    pub nombre_visible: String,
    pub monto_formateado: String,
    pub porcentaje_formateado: Option<String>, // solo en la regla de porcentajes, ej. "33,33"
    pub incluye_redondeo: bool,                // true: la parte lleva 0,01 de redondeo
}

/// Gasto compartido con su división.
#[derive(Debug, Clone, Serialize)]
pub struct GastoDto {
    pub id: String,
    pub concepto: String,
    pub monto_formateado: String,
    pub fecha: String,
    pub pagado_por_id: String,
    pub pagado_por_nombre: String,
    pub regla: ReglaDivision,
    pub divisiones: Vec<DivisionDto>,
}

/// Balance de un miembro: positivo le deben, negativo debe (RF-COM-08).
#[derive(Debug, Clone, Serialize)]
pub struct BalanceDto {
    pub usuario_id: String,
    pub username: String,
    pub nombre_visible: String,
    pub pagado_formateado: String,
    pub le_corresponde_formateado: String,
    pub balance_formateado: String, // con signo, ej. "+36,66"
    pub signo: &'static str,        // "positivo", "negativo" o "cero"
    pub proporcion_barra: u8,       // 0 a 100: largo de la barra respecto al balance más grande
}

/// Grupo con todo lo que muestra su pantalla de detalle.
#[derive(Debug, Clone, Serialize)]
pub struct GrupoDetalleDto {
    pub grupo: GrupoRemoto,
    pub miembros: Vec<MiembroDto>,
    pub gastos: Vec<GastoDto>,
    pub balances: Vec<BalanceDto>,
    pub total_gastado_formateado: String, // suma de los gastos del grupo
    pub suma_balances_formateada: String, // siempre "0,00" (INV-08); se muestra como comprobación
    #[serde(default)]
    pub es_copia_local: bool,
    #[serde(default)]
    pub actualizado_en: Option<String>,
}

impl From<GrupoDetalleRemoto> for GrupoDetalleDto {
    fn from(detalle: GrupoDetalleRemoto) -> Self {
        let decimales = detalle.grupo.decimales;
        let miembros: Vec<MiembroDto> = detalle
            .miembros
            .iter()
            .map(|m| MiembroDto {
                usuario_id: m.usuario_id.clone(),
                username: m.username.clone(),
                nombre_visible: m.nombre_visible.clone(),
                es_admin: m.rol == "ADMIN",
            })
            .collect();

        // Nombre visible de cada usuario del grupo (los gastos y divisiones solo traen id y username)
        let nombre_de = |usuario_id: &str, respaldo: &str| -> String {
            miembros
                .iter()
                .find(|m| m.usuario_id == usuario_id)
                .map(|m| m.nombre_visible.clone())
                .unwrap_or_else(|| respaldo.to_string())
        };

        let total_gastado: Decimal = detalle.gastos.iter().map(|g| g.monto).sum();
        let gastos = detalle
            .gastos
            .iter()
            .map(|g| gasto_para_pantalla(g, &nombre_de, decimales))
            .collect();

        let mayor_balance = detalle
            .balances
            .iter()
            .map(|b| b.balance.abs())
            .max()
            .unwrap_or(Decimal::ZERO);
        let suma_balances: Decimal = detalle.balances.iter().map(|b| b.balance).sum();

        let balances = detalle
            .balances
            .iter()
            .map(|b| {
                let proporcion = if mayor_balance.is_zero() {
                    0
                } else {
                    (b.balance.abs() * Decimal::from(100) / mayor_balance)
                        .round()
                        .to_u8()
                        .unwrap_or(100)
                };
                BalanceDto {
                    usuario_id: b.usuario_id.clone(),
                    username: b.username.clone(),
                    nombre_visible: b.nombre_visible.clone(),
                    pagado_formateado: formatear_monto_con_precision(b.pagado, decimales),
                    le_corresponde_formateado: formatear_monto_con_precision(
                        b.le_corresponde,
                        decimales,
                    ),
                    balance_formateado: formatear_con_signo_con_precision(b.balance, decimales),
                    signo: if b.balance > Decimal::ZERO {
                        "positivo"
                    } else if b.balance < Decimal::ZERO {
                        "negativo"
                    } else {
                        "cero"
                    },
                    proporcion_barra: proporcion,
                }
            })
            .collect();

        GrupoDetalleDto {
            grupo: detalle.grupo,
            miembros,
            gastos,
            balances,
            total_gastado_formateado: formatear_monto_con_precision(total_gastado, decimales),
            suma_balances_formateada: formatear_monto_con_precision(suma_balances, decimales),
            es_copia_local: false,
            actualizado_en: None,
        }
    }
}

fn gasto_para_pantalla(
    gasto: &GastoRemoto,
    nombre_de: &dyn Fn(&str, &str) -> String,
    decimales: u32,
) -> GastoDto {
    // Las partes se muestran en orden alfabético de usuario, el mismo orden en que se reparte el residuo
    let mut divisiones: Vec<DivisionDto> = gasto
        .divisiones
        .iter()
        .map(|d| DivisionDto {
            usuario_id: d.usuario_id.clone(),
            username: d.username.clone(),
            nombre_visible: nombre_de(&d.usuario_id, &d.username),
            monto_formateado: formatear_monto_con_precision(d.monto, decimales),
            porcentaje_formateado: d.porcentaje.map(formatear_porcentaje),
            incluye_redondeo: d.incluye_redondeo,
        })
        .collect();
    divisiones.sort_by_key(|d| d.username.to_lowercase());

    GastoDto {
        id: gasto.id.clone(),
        concepto: gasto.concepto.clone(),
        monto_formateado: formatear_monto_con_precision(gasto.monto, decimales),
        fecha: gasto.fecha.clone(),
        pagado_por_id: gasto.pagado_por.clone(),
        pagado_por_nombre: nombre_de(&gasto.pagado_por, &gasto.pagado_por),
        regla: gasto.regla,
        divisiones,
    }
}

// ---------------------------------------------------------------------------
// Vista previa de la división (RF-COM-05, INV-07, ESC-10)
// ---------------------------------------------------------------------------

/// Participante tal como lo envía el formulario "Nuevo gasto". `valor` es el porcentaje o el monto fijo
/// escrito con punto decimal ("33.33"); en partes iguales no se usa.
#[derive(Debug, Clone, Deserialize)]
pub struct ParticipanteVistaPrevia {
    pub usuario_id: String,
    pub username: String,
    pub valor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VistaPreviaPayload {
    pub monto: String, // con punto decimal, ej. "100.00"; vacío si todavía no se escribió
    pub regla: ReglaDivision,
    pub participantes: Vec<ParticipanteVistaPrevia>,
}

/// Parte calculada de un participante.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ParteVistaPrevia {
    pub usuario_id: String,
    pub username: String,
    pub monto_formateado: String,
    pub incluye_redondeo: bool,
}

/// Resultado de la vista previa: si cuadra, las partes; si no, el mensaje con la diferencia exacta.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct VistaPreviaDivisionDto {
    pub valida: bool,
    pub mensaje: Option<String>, // ej. "Los porcentajes suman 95; faltan 5"
    pub partes: Vec<ParteVistaPrevia>, // en orden alfabético de usuario
    pub total_formateado: Option<String>, // suma de las partes (igual al monto cuando es válida)
}

fn invalida(mensaje: impl Into<String>) -> VistaPreviaDivisionDto {
    VistaPreviaDivisionDto {
        valida: false,
        mensaje: Some(mensaje.into()),
        partes: Vec::new(),
        total_formateado: None,
    }
}

fn leer_decimal(texto: &str) -> Option<Decimal> {
    let limpio = texto.trim();
    if limpio.is_empty() {
        None
    } else {
        Decimal::from_str(limpio).ok()
    }
}

/// Valida las reglas comunes de división de un gasto compartido en modo online/offline/vista previa (MI-08).
pub fn validar_reglas_division(
    monto: Decimal,
    pagado_por: &str,
    regla: ReglaDivision,
    participantes: &[(String, Option<Decimal>)],
) -> Result<(), (String, String)> {
    if monto <= Decimal::ZERO {
        return Err(("monto".into(), "El monto debe ser mayor a cero.".into()));
    }
    if monto.normalize().scale() > 2 {
        return Err((
            "monto".into(),
            "El monto admite hasta dos decimales.".into(),
        ));
    }
    if pagado_por.trim().is_empty() {
        return Err((
            "pagado_por".into(),
            "Debes indicar quién pagó el gasto.".into(),
        ));
    }
    if participantes.is_empty() {
        return Err((
            "participantes".into(),
            "Elige al menos un participante.".into(),
        ));
    }

    let mut ids_vistos = std::collections::HashSet::with_capacity(participantes.len());
    for (uid, _) in participantes {
        let limpio = uid.trim();
        if limpio.is_empty() {
            return Err((
                "participantes".into(),
                "Cada participante debe tener un identificador válido.".into(),
            ));
        }
        if !ids_vistos.insert(limpio) {
            return Err((
                "participantes".into(),
                "No se permiten participantes duplicados en el gasto.".into(),
            ));
        }
    }

    let cien = Decimal::from(100);
    match regla {
        ReglaDivision::PartesIguales => Ok(()),
        ReglaDivision::Porcentajes => {
            let mut suma = Decimal::ZERO;
            for (_, valor) in participantes {
                let porcentaje = valor.ok_or_else(|| {
                    (
                        "participantes".into(),
                        "Escribe el porcentaje de cada participante.".into(),
                    )
                })?;
                if porcentaje <= Decimal::ZERO {
                    return Err((
                        "participantes".into(),
                        "Cada porcentaje debe ser mayor que cero.".into(),
                    ));
                }
                if porcentaje.normalize().scale() > 2 {
                    return Err((
                        "participantes".into(),
                        "Los porcentajes admiten hasta dos decimales.".into(),
                    ));
                }
                suma = suma.checked_add(porcentaje).ok_or_else(|| {
                    (
                        "participantes".into(),
                        "Suma de porcentajes fuera de rango.".into(),
                    )
                })?;
            }
            if suma != cien {
                let diferencia = if suma < cien {
                    format!("faltan {}", formatear_porcentaje(cien - suma))
                } else {
                    format!("sobran {}", formatear_porcentaje(suma - cien))
                };
                return Err((
                    "participantes".into(),
                    format!(
                        "Los porcentajes suman {}; {}",
                        formatear_porcentaje(suma),
                        diferencia
                    ),
                ));
            }
            Ok(())
        }
        ReglaDivision::MontosFijos => {
            let mut suma = Decimal::ZERO;
            for (_, valor) in participantes {
                let fijo = valor.ok_or_else(|| {
                    (
                        "participantes".into(),
                        "Escribe el monto de cada participante.".into(),
                    )
                })?;
                if fijo <= Decimal::ZERO {
                    return Err((
                        "participantes".into(),
                        "Cada monto debe ser mayor que cero.".into(),
                    ));
                }
                if fijo.normalize().scale() > 2 {
                    return Err((
                        "participantes".into(),
                        "Los montos admiten hasta dos decimales.".into(),
                    ));
                }
                suma = suma.checked_add(fijo).ok_or_else(|| {
                    (
                        "participantes".into(),
                        "Suma de montos fuera de rango.".into(),
                    )
                })?;
            }
            if suma != monto {
                let diferencia = if suma < monto {
                    format!("faltan {}", formatear_monto(monto - suma))
                } else {
                    format!("sobran {}", formatear_monto(suma - monto))
                };
                return Err((
                    "participantes".into(),
                    format!("Los montos suman {}; {}", formatear_monto(suma), diferencia),
                ));
            }
            Ok(())
        }
    }
}

/// Calcula la vista previa de la división de un gasto.
pub fn previsualizar_division(datos: &VistaPreviaPayload) -> VistaPreviaDivisionDto {
    previsualizar_division_con_precision(datos, 2)
}

pub fn previsualizar_division_con_precision(
    datos: &VistaPreviaPayload,
    decimales: u32,
) -> VistaPreviaDivisionDto {
    if !(2..=8).contains(&decimales) {
        return invalida("La precisión debe estar entre 2 y 8 decimales.");
    }

    let mut ids = std::collections::HashSet::new();
    for participante in &datos.participantes {
        if participante.usuario_id.trim().is_empty() {
            return invalida("El identificador del participante es obligatorio.");
        }
        if !ids.insert(participante.usuario_id.as_str()) {
            return invalida("Hay participantes duplicados en la división.");
        }
    }
    let monto = match leer_decimal(&datos.monto) {
        Some(m) => m,
        None => return invalida("Escribe el monto del gasto para ver cómo se divide."),
    };
    if monto <= Decimal::ZERO {
        return invalida("El monto debe ser mayor que cero.");
    }
    if monto.normalize().scale() > decimales {
        return invalida(format!("El monto admite hasta {decimales} decimales."));
    }
    if datos.participantes.is_empty() {
        return invalida("Elige al menos un participante.");
    }

    let mut ids_vistos = std::collections::HashSet::with_capacity(datos.participantes.len());
    for p in &datos.participantes {
        if !ids_vistos.insert(p.usuario_id.trim()) {
            return invalida("No se permiten participantes duplicados en el gasto.");
        }
    }

    // Orden alfabético por nombre de usuario: así se reparte el residuo (igual que el servidor)
    let mut participantes = datos.participantes.clone();
    participantes.sort_by_key(|p| p.username.to_lowercase());

    let cien = Decimal::from(100);
    let partes_truncadas: Vec<(ParticipanteVistaPrevia, Decimal)> = match datos.regla {
        ReglaDivision::PartesIguales => {
            let cantidad = Decimal::from(participantes.len());
            let base = (monto / cantidad).trunc_with_scale(decimales);
            participantes.into_iter().map(|p| (p, base)).collect()
        }
        ReglaDivision::Porcentajes => {
            let mut suma = Decimal::ZERO;
            let mut lista = Vec::with_capacity(participantes.len());
            for p in participantes {
                let porcentaje = match p.valor.as_deref().and_then(leer_decimal) {
                    Some(v) => v,
                    None => return invalida("Escribe el porcentaje de cada participante."),
                };
                if porcentaje <= Decimal::ZERO {
                    return invalida("Cada porcentaje debe ser mayor que cero.");
                }
                if porcentaje.normalize().scale() > 2 {
                    return invalida("Los porcentajes admiten hasta dos decimales.");
                }
                suma = match suma.checked_add(porcentaje) {
                    Some(valor) => valor,
                    None => return invalida("La suma de porcentajes excede el rango permitido."),
                };
                lista.push((p, porcentaje));
            }
            if suma != cien {
                let diferencia = if suma < cien {
                    format!("faltan {}", formatear_porcentaje(cien - suma))
                } else {
                    format!("sobran {}", formatear_porcentaje(suma - cien))
                };
                return invalida(format!(
                    "Los porcentajes suman {}; {}",
                    formatear_porcentaje(suma),
                    diferencia
                ));
            }
            let mut partes = Vec::with_capacity(lista.len());
            for (participante, porcentaje) in lista {
                let parte = match monto
                    .checked_mul(porcentaje)
                    .and_then(|valor| valor.checked_div(cien))
                {
                    Some(valor) => valor.trunc_with_scale(decimales),
                    None => {
                        return invalida("El cálculo del porcentaje excede el rango permitido.")
                    }
                };
                partes.push((participante, parte));
            }
            partes
        }
        ReglaDivision::MontosFijos => {
            let mut suma = Decimal::ZERO;
            let mut lista = Vec::with_capacity(participantes.len());
            for p in participantes {
                let fijo = match p.valor.as_deref().and_then(leer_decimal) {
                    Some(v) => v,
                    None => return invalida("Escribe el monto de cada participante."),
                };
                if fijo <= Decimal::ZERO {
                    return invalida("Cada monto debe ser mayor que cero.");
                }
                if fijo.normalize().scale() > decimales {
                    return invalida(format!("Los montos admiten hasta {decimales} decimales."));
                }
                suma = match suma.checked_add(fijo) {
                    Some(valor) => valor,
                    None => return invalida("La suma de montos excede el rango permitido."),
                };
                lista.push((p, fijo));
            }
            if suma != monto {
                let diferencia = if suma < monto {
                    format!(
                        "faltan {}",
                        formatear_monto_con_precision(monto - suma, decimales)
                    )
                } else {
                    format!(
                        "sobran {}",
                        formatear_monto_con_precision(suma - monto, decimales)
                    )
                };
                return invalida(format!(
                    "Los montos suman {}; {}",
                    formatear_monto_con_precision(suma, decimales),
                    diferencia
                ));
            }
            lista
        }
    };

    // Residuo: lo que falta para llegar al total; se reparte de a un céntimo en orden alfabético
    let suma_truncada: Decimal = partes_truncadas.iter().map(|(_, parte)| *parte).sum();
    let mut residuo = monto - suma_truncada;
    let un_centimo = Decimal::new(1, decimales);

    let mut total = Decimal::ZERO;
    let partes = partes_truncadas
        .into_iter()
        .map(|(p, base)| {
            let (parte, con_redondeo) = if residuo > Decimal::ZERO {
                residuo -= un_centimo;
                (base + un_centimo, true)
            } else {
                (base, false)
            };
            total += parte;
            ParteVistaPrevia {
                usuario_id: p.usuario_id,
                username: p.username,
                monto_formateado: formatear_monto_con_precision(parte, decimales),
                incluye_redondeo: con_redondeo,
            }
        })
        .collect();

    VistaPreviaDivisionDto {
        valida: true,
        mensaje: None,
        partes,
        total_formateado: Some(formatear_monto_con_precision(total, decimales)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn participante(username: &str, valor: Option<&str>) -> ParticipanteVistaPrevia {
        ParticipanteVistaPrevia {
            usuario_id: format!("id-{username}"),
            username: username.to_string(),
            valor: valor.map(str::to_string),
        }
    }

    fn montos(vista: &VistaPreviaDivisionDto) -> Vec<(&str, &str, bool)> {
        vista
            .partes
            .iter()
            .map(|p| {
                (
                    p.username.as_str(),
                    p.monto_formateado.as_str(),
                    p.incluye_redondeo,
                )
            })
            .collect()
    }

    #[test]
    fn test_formato_de_montos() {
        assert_eq!(formatear_monto(Decimal::new(123456, 2)), "1.234,56");
        assert_eq!(formatear_monto(Decimal::new(-4833, 2)), "−48,33");
        assert_eq!(formatear_con_signo(Decimal::new(3666, 2)), "+36,66");
        assert_eq!(formatear_con_signo(Decimal::ZERO), "0,00");
        assert_eq!(formatear_porcentaje(Decimal::new(9500, 2)), "95");
    }

    // Ejemplos de la sección 2.4 de la Entrega 6
    #[test]
    fn test_partes_iguales_100_entre_tres() {
        let vista = previsualizar_division(&VistaPreviaPayload {
            monto: "100.00".into(),
            regla: ReglaDivision::PartesIguales,
            participantes: vec![
                participante("carla", None),
                participante("ana", None),
                participante("beto", None),
            ],
        });
        assert!(vista.valida);
        assert_eq!(
            montos(&vista),
            vec![
                ("ana", "33,34", true),
                ("beto", "33,33", false),
                ("carla", "33,33", false)
            ]
        );
        assert_eq!(vista.total_formateado.as_deref(), Some("100,00"));
    }

    #[test]
    fn test_porcentajes_10_con_residuo() {
        let vista = previsualizar_division(&VistaPreviaPayload {
            monto: "10.00".into(),
            regla: ReglaDivision::Porcentajes,
            participantes: vec![
                participante("ana", Some("33.33")),
                participante("beto", Some("33.33")),
                participante("carla", Some("33.34")),
            ],
        });
        assert_eq!(
            montos(&vista),
            vec![
                ("ana", "3,34", true),
                ("beto", "3,33", false),
                ("carla", "3,33", false)
            ]
        );
    }

    #[test]
    fn test_montos_fijos_sin_redondeo() {
        let vista = previsualizar_division(&VistaPreviaPayload {
            monto: "120.00".into(),
            regla: ReglaDivision::MontosFijos,
            participantes: vec![
                participante("ana", Some("50.00")),
                participante("beto", Some("40.00")),
                participante("carla", Some("30.00")),
            ],
        });
        assert_eq!(
            montos(&vista),
            vec![
                ("ana", "50,00", false),
                ("beto", "40,00", false),
                ("carla", "30,00", false)
            ]
        );
    }

    #[test]
    fn test_porcentajes_que_no_suman_100_indican_la_diferencia() {
        let vista = previsualizar_division(&VistaPreviaPayload {
            monto: "60.00".into(),
            regla: ReglaDivision::Porcentajes,
            participantes: vec![
                participante("ana", Some("50")),
                participante("beto", Some("25")),
                participante("carla", Some("20")),
            ],
        });
        assert!(!vista.valida);
        assert_eq!(
            vista.mensaje.as_deref(),
            Some("Los porcentajes suman 95; faltan 5")
        );
    }

    #[test]
    fn test_montos_que_no_suman_el_total_indican_la_diferencia() {
        let vista = previsualizar_division(&VistaPreviaPayload {
            monto: "120.00".into(),
            regla: ReglaDivision::MontosFijos,
            participantes: vec![
                participante("ana", Some("50")),
                participante("beto", Some("68")),
            ],
        });
        assert_eq!(
            vista.mensaje.as_deref(),
            Some("Los montos suman 118,00; faltan 2,00")
        );
    }

    #[test]
    fn test_un_solo_participante_se_lleva_todo() {
        let vista = previsualizar_division(&VistaPreviaPayload {
            monto: "99.99".into(),
            regla: ReglaDivision::PartesIguales,
            participantes: vec![participante("ana", None)],
        });
        assert_eq!(montos(&vista), vec![("ana", "99,99", false)]);
    }
}

#[cfg(test)]
mod precision_tests {
    use super::*;

    fn participante(id: &str, valor: Option<&str>) -> ParticipanteVistaPrevia {
        ParticipanteVistaPrevia {
            usuario_id: id.into(),
            username: id.into(),
            valor: valor.map(str::to_string),
        }
    }

    #[test]
    fn vista_previa_conserva_ocho_decimales() {
        let datos = VistaPreviaPayload {
            monto: "0.00000003".into(),
            regla: ReglaDivision::PartesIguales,
            participantes: vec![participante("ana", None), participante("beto", None)],
        };

        let vista = previsualizar_division_con_precision(&datos, 8);
        assert!(vista.valida, "{:?}", vista.mensaje);
        assert_eq!(vista.partes[0].monto_formateado, "0,00000002");
        assert_eq!(vista.partes[1].monto_formateado, "0,00000001");
        assert_eq!(vista.total_formateado.as_deref(), Some("0,00000003"));
        assert!(!previsualizar_division_con_precision(&datos, 2).valida);
    }

    #[test]
    fn rechaza_participantes_duplicados_en_todas_las_reglas() {
        for regla in [
            ReglaDivision::PartesIguales,
            ReglaDivision::Porcentajes,
            ReglaDivision::MontosFijos,
        ] {
            let datos = VistaPreviaPayload {
                monto: "100".into(),
                regla,
                participantes: vec![
                    participante("ana", Some("50")),
                    participante("ana", Some("50")),
                ],
            };
            let vista = previsualizar_division(&datos);
            assert!(!vista.valida);
            assert!(vista.mensaje.unwrap().contains("duplicados"));
        }
    }

    #[test]
    fn ceros_sobrantes_no_invalidan_la_vista() {
        let datos = VistaPreviaPayload {
            monto: "10.0000".into(),
            regla: ReglaDivision::Porcentajes,
            participantes: vec![participante("ana", Some("100.0000"))],
        };
        let vista = previsualizar_division(&datos);
        assert!(vista.valida, "{:?}", vista.mensaje);
        assert_eq!(vista.total_formateado.as_deref(), Some("10,00"));
    }

    #[test]
    fn desbordamiento_de_porcentaje_devuelve_vista_invalida() {
        let datos = VistaPreviaPayload {
            monto: Decimal::MAX.to_string(),
            regla: ReglaDivision::Porcentajes,
            participantes: vec![participante("ana", Some("100"))],
        };
        let vista = previsualizar_division(&datos);
        assert!(!vista.valida);
        assert!(vista.mensaje.unwrap().contains("rango"));
    }

    #[test]
    fn formato_con_precision_conserva_montos_pequenos_y_signo() {
        let monto = Decimal::new(1, 8);
        assert_eq!(formatear_monto_con_precision(monto, 8), "0,00000001");
        assert_eq!(formatear_con_signo_con_precision(-monto, 8), "−0,00000001");
        assert_eq!(formatear_con_signo_con_precision(monto, 8), "+0,00000001");
    }
}
