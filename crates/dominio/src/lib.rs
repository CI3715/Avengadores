pub mod categoria;
pub mod cuenta;
pub mod errores;
pub mod evento;
pub mod fusion;
pub mod moneda;
pub mod monto;
pub mod movimiento;
pub mod presupuesto;
pub mod tasa;

pub use categoria::{
    buscar_categoria_base, catalogo_categorias_base, es_categoria_base, normalizar_texto,
    validar_eliminacion_categoria, validar_hermanas_sin_duplicado, validar_jerarquia_categoria,
    validar_nombre_categoria, Categoria, TipoCategoria,
};
pub use cuenta::{
    calcular_composicion_cuenta, calcular_saldo_cuenta, ComposicionSaldo, Cuenta, TipoCuenta,
};
pub use errores::{ErrorDominio, TasaFaltanteError};
pub use evento::{
    CategoriaArchivada, CategoriaCreada, CategoriaEliminada, CategoriaRenombrada, CuentaCreada,
    EventoLibro, GastoDeGrupoAplicado, MonedaBaseCambiada, MonedaCreada, MovimientoCorregido,
    MovimientoRegistrado, PresupuestoDefinido, PresupuestoQuitado, TasaEliminada, TasaRegistrada,
    CATEGORIA_GRUPO_POR_DEFECTO,
};
pub use moneda::{
    buscar_moneda_personalizada, catalogo_base, es_moneda_base, limpiar_monedas_personalizadas,
    registrar_moneda_personalizada, validar_codigo_moneda, validar_inmutabilidad_moneda_base,
    validar_moneda_propia, CodigoMoneda, Moneda, MonedaPropia,
};
pub use monto::Monto;
pub use movimiento::{Movimiento, TipoMovimiento};
pub use presupuesto::{
    validar_anio_mes, validar_parametros_presupuesto, UMBRAL_PORCENTAJE_POR_DEFECTO,
};
pub use tasa::{HistorialTasas, TasaAplicada, TasaCambio};

pub use fusion::{fusionar_evento, ordenar_eventos_canonicamente, ResultadoFusion};
