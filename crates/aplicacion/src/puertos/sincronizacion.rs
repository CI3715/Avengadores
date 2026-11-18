use dominio::GastoDeGrupoAplicado;

use crate::{errores::ErrorAplicacion, puertos::RepositorioLibro};

/// Persistencia local de las cuotas y del avance de sincronización.
///
/// La implementación debe guardar el lote completo y el cursor
/// en una única transacción. Ante cualquier error, revierte todo.
pub trait RepositorioSincronizacion: RepositorioLibro {
    /// Devuelve cero si este usuario todavía no ha sincronizado.
    fn obtener_cursor(
        &self,
        usuario_id: &str,
    ) -> Result<i64, ErrorAplicacion>;

    /// IDs del servidor ya aplicados al libro de este usuario.
    fn eventos_servidor_aplicados(
        &self,
        usuario_id: &str,
    ) -> Result<std::collections::HashSet<String>, ErrorAplicacion>;

    /// Guarda cuotas nuevas y cursor en la misma transacción.
    ///
    /// Repetir un evento_servidor_id debe omitirlo sin alterar saldos.
    /// Si el cursor actual difiere del esperado, rechaza el lote
    /// para evitar que una sincronización concurrente pierda avances.
    /// Retorna la cantidad de cuotas que realmente se insertaron.
    fn guardar_lote_con_cursor(
        &mut self,
        usuario_id: &str,
        cursor_esperado: i64,
        cursor_nuevo: i64,
        cuotas: &[GastoDeGrupoAplicado],
    ) -> Result<usize, ErrorAplicacion>;
}
