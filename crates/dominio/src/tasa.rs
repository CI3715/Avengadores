use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errores::{ErrorDominio, TasaFaltanteError};

/// Alejandro: Entidad TasaCambio (RF-CAM-03, Decisión 1.A)
/// Representa el valor de conversión entre dos monedas en una fecha y fuente específicas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TasaCambio {
    pub id: Uuid,
    pub moneda_origen: String,
    pub moneda_destino: String,
    pub valor: Decimal,
    pub fecha: NaiveDate,
    pub fuente: String,
    pub timestamp: DateTime<Utc>,
}

impl TasaCambio {
    /// Alejandro: Crea y valida una nueva TasaCambio garantizando RF-CAM-03
    #[allow(clippy::too_many_arguments)]
    pub fn nueva(
        id: Uuid,
        moneda_origen: impl Into<String>,
        moneda_destino: impl Into<String>,
        valor: Decimal,
        fecha: NaiveDate,
        fuente: impl Into<String>,
        timestamp: DateTime<Utc>,
        fecha_actual: Option<NaiveDate>,
    ) -> Result<Self, ErrorDominio> {
        let origen = moneda_origen.into().trim().to_uppercase();
        let destino = moneda_destino.into().trim().to_uppercase();
        let fuente_str = fuente.into().trim().to_string();

        Self::validar_parametros(&origen, &destino, valor, fecha, &fuente_str, fecha_actual)?;

        Ok(Self {
            id,
            moneda_origen: origen,
            moneda_destino: destino,
            valor,
            fecha,
            fuente: fuente_str,
            timestamp,
        })
    }

    /// Alejandro: Reglas de validación al registrar tasas (RF-CAM-03):
    /// - Par válido: origen y destino deben ser distintos.
    /// - Valor estrictamente positivo: valor > 0 con un máximo de 8 decimales. Rechaza 0 o negativos.
    /// - Fecha no futura: no puede superar la fecha actual del sistema.
    /// - Fuente obligatoria: texto no vacío (ej: "BCV", "casa de cambio").
    pub fn validar_parametros(
        origen: &str,
        destino: &str,
        valor: Decimal,
        fecha: NaiveDate,
        fuente: &str,
        fecha_actual: Option<NaiveDate>,
    ) -> Result<(), ErrorDominio> {
        let o = origen.trim();
        let d = destino.trim();

        if o.is_empty() {
            return Err(ErrorDominio::TasaInvalida {
                campo: "moneda_origen",
                mensaje: "Selecciona la moneda de origen de la tasa.".to_string(),
            });
        }

        if d.is_empty() {
            return Err(ErrorDominio::TasaInvalida {
                campo: "moneda_destino",
                mensaje: "Selecciona la moneda de destino de la tasa.".to_string(),
            });
        }

        if o.eq_ignore_ascii_case(d) {
            return Err(ErrorDominio::TasaInvalida {
                campo: "moneda_destino",
                mensaje: "La moneda de origen y la de destino deben ser distintas entre sí."
                    .to_string(),
            });
        }

        if valor <= Decimal::ZERO {
            return Err(ErrorDominio::TasaInvalida {
                campo: "valor",
                mensaje: "El valor de la tasa de cambio debe ser estrictamente mayor que cero."
                    .to_string(),
            });
        }

        if valor.scale() > 8 {
            return Err(ErrorDominio::TasaInvalida {
                campo: "valor",
                mensaje: "El valor de la tasa no puede tener más de 8 decimales.".to_string(),
            });
        }

        if fuente.trim().is_empty() {
            return Err(ErrorDominio::TasaInvalida {
                campo: "fuente",
                mensaje: "Escribe la fuente de la tasa de cambio (ej. 'BCV', 'casa de cambio')."
                    .to_string(),
            });
        }

        if let Some(hoy) = fecha_actual {
            if fecha > hoy {
                return Err(ErrorDominio::TasaInvalida {
                    campo: "fecha",
                    mensaje: "La fecha de la tasa no puede superar la fecha actual del sistema."
                        .to_string(),
                });
            }
        }

        Ok(())
    }
}

/// Alejandro: Value Object TasaAplicada (Decisión 1.A)
/// Modela la tasa resuelta (directa o inversa) para realizar una conversión exacta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TasaAplicada {
    pub par_original: String,
    pub valor_original: Decimal,
    pub factor_multiplicador: Decimal, // valor directo o (1 / valor) si inversa
    pub fecha: NaiveDate,
    pub fuente: String,
    pub es_inversa: bool,
}

/// Alejandro: Value Object HistorialTasas (Decisión 1.A)
/// Encapsula las tasas de cambio registradas y resuelve la tasa vigente respetando INV-02 e INV-03.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistorialTasas {
    tasas: Vec<TasaCambio>,
}

impl HistorialTasas {
    pub fn new(tasas: Vec<TasaCambio>) -> Self {
        Self { tasas }
    }

    /// Alejandro: Resuelve la tasa aplicable para un par en una fecha de consulta dada (RF-CAM-04, INV-02).
    ///
    /// 1. Si origen == destino: factor = 1.0, "Misma Moneda".
    /// 2. Filtra tasas activas con fecha <= fecha_consulta.
    /// 3. Busca tasa directa (origen -> destino). Si hay varias en la misma fecha, desempata por timestamp DESC.
    /// 4. Si no existe directa, busca inversa (destino -> origen).
    ///    Calcula factor = Decimal::ONE / tasa.valor (sin redondeo prematuro, INV-03).
    /// 5. Si no existe ninguna, retorna TasaFaltanteError (INV-02). Prohíbe triangulaciones o tasas cruzadas.
    pub fn obtener_tasa_vigente(
        &self,
        origen: &str,
        destino: &str,
        fecha_consulta: NaiveDate,
    ) -> Result<TasaAplicada, TasaFaltanteError> {
        let origen_norm = origen.trim();
        let destino_norm = destino.trim();

        // 1. Misma moneda: factor neutro 1
        if origen_norm.eq_ignore_ascii_case(destino_norm) {
            return Ok(TasaAplicada {
                par_original: format!("{}/{}", origen_norm, destino_norm),
                valor_original: Decimal::ONE,
                factor_multiplicador: Decimal::ONE,
                fecha: fecha_consulta,
                fuente: "Misma Moneda".to_string(),
                es_inversa: false,
            });
        }

        // Filtrar tasas cuya fecha sea menor o igual a la fecha de consulta
        let candidatas: Vec<&TasaCambio> = self
            .tasas
            .iter()
            .filter(|t| t.fecha <= fecha_consulta)
            .collect();

        // 2. Buscar tasa directa (origen -> destino).
        // Si hay varias fechas, gana la fecha más reciente (DESC); si empatan en fecha, desempate por timestamp DESC.
        let mut directas: Vec<&TasaCambio> = candidatas
            .iter()
            .copied()
            .filter(|t| {
                t.moneda_origen.eq_ignore_ascii_case(origen_norm)
                    && t.moneda_destino.eq_ignore_ascii_case(destino_norm)
            })
            .collect();

        directas.sort_by(|a, b| b.fecha.cmp(&a.fecha).then(b.timestamp.cmp(&a.timestamp)));

        if let Some(directa) = directas.first() {
            return Ok(TasaAplicada {
                par_original: format!("{}/{}", directa.moneda_origen, directa.moneda_destino),
                valor_original: directa.valor,
                factor_multiplicador: directa.valor,
                fecha: directa.fecha,
                fuente: directa.fuente.clone(),
                es_inversa: false,
            });
        }

        // 3. Si no existe directa, buscar tasa inversa (destino -> origen)
        let mut inversas: Vec<&TasaCambio> = candidatas
            .iter()
            .copied()
            .filter(|t| {
                t.moneda_origen.eq_ignore_ascii_case(destino_norm)
                    && t.moneda_destino.eq_ignore_ascii_case(origen_norm)
            })
            .collect();

        inversas.sort_by(|a, b| b.fecha.cmp(&a.fecha).then(b.timestamp.cmp(&a.timestamp)));

        if let Some(inversa) = inversas.first() {
            // Factor multiplicador = 1 / valor (sin redondeo prematuro INV-03)
            let factor = Decimal::ONE
                .checked_div(inversa.valor)
                .ok_or_else(|| ErrorDominio::TasaInvalida {
                    campo: "valor",
                    mensaje: "División por cero al calcular la tasa inversa.".to_string(),
                })?;

            return Ok(TasaAplicada {
                par_original: format!("{}/{}", inversa.moneda_origen, inversa.moneda_destino),
                valor_original: inversa.valor,
                factor_multiplicador: factor,
                fecha: inversa.fecha,
                fuente: inversa.fuente.clone(),
                es_inversa: true,
            });
        }

        // 4. Si no existe ninguna, retorna TasaFaltanteError (INV-02)
        Err(ErrorDominio::TasaFaltante {
            origen: origen_norm.to_string(),
            destino: destino_norm.to_string(),
            fecha: fecha_consulta,
        })
    }

    /// Alejandro: Convierte un monto hacia la moneda destino con precisión total intermedia
    /// y redondeo final único al número de decimales de la moneda base (INV-01, INV-02, INV-03).
    pub fn convertir_monto(
        &self,
        monto: Decimal,
        origen: &str,
        destino: &str,
        decimales_destino: u8,
        fecha_consulta: NaiveDate,
    ) -> Result<(Decimal, TasaAplicada), ErrorDominio> {
        let tasa = self.obtener_tasa_vigente(origen, destino, fecha_consulta)?;

        let monto_convertido_exacto = if tasa.es_inversa {
            // Para inversa, monto / valor_original mantiene exactitud matemática directa
            monto
                .checked_div(tasa.valor_original)
                .unwrap_or(monto * tasa.factor_multiplicador)
        } else {
            monto * tasa.factor_multiplicador
        };

        // Redondeo final único a los decimales de la moneda base (INV-03)
        let monto_final = monto_convertido_exacto.round_dp(u32::from(decimales_destino));

        Ok((monto_final, tasa))
    }
}
