pub mod consultar_patrimonio;
pub mod corregir_movimiento;
pub mod crear_cuenta;
pub mod gestionar_categorias;
pub mod listar_cuentas;
pub mod listar_monedas;
pub mod obtener_detalle_cuenta;
pub mod registrar_movimiento;

pub use consultar_patrimonio::ConsultarPatrimonioUseCase;
pub use corregir_movimiento::{CorregirMovimientoCmd, CorregirMovimientoUseCase};
pub use crear_cuenta::{CrearCuentaCmd, CrearCuentaUseCase};
pub use gestionar_categorias::{CrearCategoriaCmd, CrearCategoriaUseCase, ListarCategoriasUseCase};
pub use listar_cuentas::ListarCuentasUseCase;
pub use listar_monedas::ListarMonedasUseCase;
pub use obtener_detalle_cuenta::ObtenerDetalleCuentaUseCase;
pub use registrar_movimiento::{RegistrarMovimientoCmd, RegistrarMovimientoUseCase};

pub mod eliminar_tasa;
pub mod gestionar_moneda_base;
pub mod gestionar_monedas;
pub mod listar_tasas;
pub mod registrar_tasa;

pub use eliminar_tasa::EliminarTasaUseCase;
pub use gestionar_moneda_base::GestionarMonedaBaseUseCase;
pub use gestionar_monedas::GestionarMonedasUseCase;
pub use listar_tasas::ListarTasasUseCase;
pub use registrar_tasa::RegistrarTasaUseCase;

pub mod aplicar_cuota_de_grupo;
pub use aplicar_cuota_de_grupo::{
    derivar_uuid_cuota_servidor, AplicarCuotaDeGrupoDto, AplicarCuotaDeGrupoUseCase,
    ReporteAplicarCuotas,
};

pub mod exportar_libro;
pub mod importar_libro;
pub mod sugerir_categoria;

pub use exportar_libro::{ExportarLibroUseCase, FORMATO_EXPORTACION_V1};
pub use importar_libro::ImportarLibroUseCase;
pub use sugerir_categoria::{
    buscar_en_diccionario_fabrica, extraer_palabras_significativas, resolver_empate_categoria,
    IndiceSugerencias, OrigenSugerencia, SugerenciaCategoriaDto, SugerirCategoriaUseCase,
};

pub use gestionar_categorias::{
    ArchivarCategoriaUseCase, EliminarCategoriaUseCase, RenombrarCategoriaUseCase,
};

pub mod gestionar_presupuestos;
pub use gestionar_presupuestos::{
    DefinirPresupuestoDto, DefinirPresupuestoUseCase, QuitarPresupuestoDto,
    QuitarPresupuestoUseCase,
};

pub use gestionar_presupuestos::{ConsultarPresupuestosMesUseCase, PresupuestoMesDto};

pub mod consultar_gasto_por_categoria;
pub use consultar_gasto_por_categoria::{
    ConsultaGastoPorCategoriaDto, ConsultarGastoPorCategoriaUseCase, GastoCategoriaDto,
    InformeGastoPorCategoriaDto,
};

pub mod consultar_informes_e10;
pub use consultar_informes_e10::{
    ConsultarEvolucionMensualUseCase, ConsultarEvolucionPatrimonioUseCase,
};
