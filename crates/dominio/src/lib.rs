pub mod categoria;
pub mod cuenta;
pub mod errores;
pub mod evento;
pub mod moneda;
pub mod monto;
pub mod movimiento;
pub mod tasa;
pub mod fusion;

pub use categoria::{
    buscar_categoria_base, catalogo_categorias_base, es_categoria_base, Categoria, TipoCategoria,
};
pub use cuenta::{
    calcular_composicion_cuenta, calcular_saldo_cuenta, ComposicionSaldo, Cuenta, TipoCuenta,
};
pub use errores::{ErrorDominio, TasaFaltanteError};
pub use evento::{
    CategoriaCreada, CuentaCreada, EventoLibro, MonedaBaseCambiada, MonedaCreada,
    MovimientoCorregido, MovimientoRegistrado, TasaEliminada, TasaRegistrada,
};
pub use moneda::{
    buscar_moneda_personalizada, catalogo_base, es_moneda_base, limpiar_monedas_personalizadas,
    registrar_moneda_personalizada, validar_codigo_moneda, validar_inmutabilidad_moneda_base,
    validar_moneda_propia, CodigoMoneda, Moneda, MonedaPropia,
};
pub use monto::Monto;
pub use movimiento::{Movimiento, TipoMovimiento};
pub use tasa::{HistorialTasas, TasaAplicada, TasaCambio};

pub use evento::GastoDeGrupoAplicado;
pub use fusion::{fusionar_evento, ordenar_eventos_canonicamente, ResultadoFusion};

