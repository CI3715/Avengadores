use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use rust_decimal::Decimal;
use std::sync::Mutex;
use uuid::Uuid;

use aplicacion::casos_de_uso::{
    CorregirMovimientoCmd, CorregirMovimientoUseCase, CrearCategoriaCmd, CrearCategoriaUseCase,
    CrearCuentaCmd, CrearCuentaUseCase, ListarCategoriasUseCase, ListarCuentasUseCase,
    ListarMonedasUseCase, ObtenerDetalleCuentaUseCase, RegistrarMovimientoCmd,
    RegistrarMovimientoUseCase,
};
use aplicacion::errores::ErrorAplicacion;
use aplicacion::puertos::{GeneradorId, Reloj, RepositorioLibro};
use dominio::{ErrorDominio, EventoLibro};

/// Implementacion de prueba en memoria (test double) para el puerto RepositorioLibro.
/// Permite ejecutar la suite completa de casos de uso sin interactuar con SQLite ni con la red.
#[derive(Default)]
struct RepositorioEnMemoriaFake {
    eventos: Vec<EventoLibro>,
}

impl RepositorioLibro for RepositorioEnMemoriaFake {
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion> {
        self.eventos.push(evento.clone());
        Ok(())
    }

    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion> {
        Ok(self.eventos.clone())
    }

    fn existe_cuenta_con_nombre(&self, nombre: &str) -> Result<bool, ErrorAplicacion> {
        let nombre_normalizado = nombre.trim().to_lowercase();
        for evento in &self.eventos {
            if let EventoLibro::CuentaCreada(cuenta) = evento {
                if cuenta.nombre.trim().to_lowercase() == nombre_normalizado {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

/// Adaptador de prueba para el puerto Reloj que retorna una marca temporal fija y determinista.
struct RelojFijo(DateTime<Utc>);

impl Reloj for RelojFijo {
    fn ahora(&self) -> DateTime<Utc> {
        self.0
    }
}

/// Adaptador de prueba para el puerto GeneradorId que emite UUIDs secuenciales predecibles.
struct GeneradorIdSecuencial(Mutex<u128>);

impl GeneradorIdSecuencial {
    fn nuevo() -> Self {
        Self(Mutex::new(0))
    }
}

impl GeneradorId for GeneradorIdSecuencial {
    fn nuevo_id(&self) -> Uuid {
        let mut contador = self.0.lock().unwrap();
        *contador += 1;
        Uuid::from_u128(*contador)
    }
}

fn crear_entorno_prueba() -> (RepositorioEnMemoriaFake, RelojFijo, GeneradorIdSecuencial) {
    let repo = RepositorioEnMemoriaFake::default();
    let reloj = RelojFijo(Utc.with_ymd_and_hms(2026, 10, 20, 12, 0, 0).unwrap());
    let generador = GeneradorIdSecuencial::nuevo();
    (repo, reloj, generador)
}

#[test]
fn test_listar_monedas_catalogo_base() {
    let use_case = ListarMonedasUseCase::nuevo();
    let monedas = use_case.ejecutar();

    assert!(
        monedas.len() >= 4,
        "El catalogo base debe incluir al menos VES, USD, EUR y USDT"
    );
    let codigos: Vec<_> = monedas.iter().map(|m| m.codigo.as_str()).collect();
    assert!(codigos.contains(&"VES"), "Debe incluir moneda VES");
    assert!(codigos.contains(&"USD"), "Debe incluir moneda USD");
    assert!(codigos.contains(&"EUR"), "Debe incluir moneda EUR");
    assert!(codigos.contains(&"USDT"), "Debe incluir moneda USDT");

    for moneda in &monedas {
        assert_eq!(
            moneda.decimales, 2,
            "La moneda {} debe operar con 2 decimales",
            moneda.codigo
        );
        assert!(
            !moneda.simbolo.is_empty(),
            "La moneda {} debe tener simbolo definido",
            moneda.codigo
        );
    }
}

#[test]
fn test_crear_cuenta_flujo_exitoso() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();
    let mut use_case = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");

    let cmd = CrearCuentaCmd {
        nombre: "Cuenta Nomina Banesco".to_string(),
        tipo: "banco".to_string(),
        moneda: "VES".to_string(),
        saldo_inicial: Decimal::new(125050, 2),
    };

    let resultado = use_case.ejecutar(cmd);
    assert!(
        resultado.is_ok(),
        "La creacion de cuenta valida debio ser exitosa"
    );

    let dto = resultado.unwrap();
    assert_eq!(dto.nombre, "Cuenta Nomina Banesco");
    assert_eq!(dto.tipo, "banco");
    assert_eq!(dto.moneda, "VES");
    assert_eq!(dto.simbolo_moneda, "Bs.");
    assert_eq!(dto.saldo_inicial, Decimal::new(125050, 2));
    assert_eq!(dto.saldo_actual, Decimal::new(125050, 2));

    assert_eq!(
        repo.eventos.len(),
        1,
        "Debio persistirse exactamente un evento CuentaCreada"
    );
}

#[test]
fn test_rechazo_nombre_vacio_o_espacios() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();
    let mut use_case = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");

    let casos_invalidos = vec!["", "   ", "\t\n"];
    for nombre in casos_invalidos {
        let cmd = CrearCuentaCmd {
            nombre: nombre.to_string(),
            tipo: "efectivo".to_string(),
            moneda: "USD".to_string(),
            saldo_inicial: Decimal::new(1000, 2),
        };

        let resultado = use_case.ejecutar(cmd);
        assert!(
            resultado.is_err(),
            "Se debio rechazar el nombre en blanco: '{}'",
            nombre
        );
        let error = resultado.unwrap_err();
        assert_eq!(
            error.campo(),
            "nombre",
            "El error debe senalar explicitamente al campo 'nombre'"
        );
    }
}

#[test]
fn test_rechazo_nombre_duplicado_case_insensitive() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();
    let mut use_case = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");

    let cmd1 = CrearCuentaCmd {
        nombre: "Billetera Efectivo".to_string(),
        tipo: "efectivo".to_string(),
        moneda: "USD".to_string(),
        saldo_inicial: Decimal::new(5000, 2),
    };
    assert!(use_case.ejecutar(cmd1).is_ok());

    let cmd2 = CrearCuentaCmd {
        nombre: "  billetera efectivo  ".to_string(),
        tipo: "efectivo".to_string(),
        moneda: "USD".to_string(),
        saldo_inicial: Decimal::new(2000, 2),
    };

    let resultado = use_case.ejecutar(cmd2);
    assert!(
        resultado.is_err(),
        "Debio rechazar nombre duplicado insensible a mayusculas/minusculas"
    );
    let error = resultado.unwrap_err();
    assert_eq!(error.campo(), "nombre");
    assert!(matches!(
        error,
        ErrorAplicacion::Dominio(ErrorDominio::NombreDuplicado { .. })
    ));
}

#[test]
fn test_rechazo_moneda_desconocida() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();
    let mut use_case = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");

    let cmd = CrearCuentaCmd {
        nombre: "Cripto Exotica".to_string(),
        tipo: "billetera_digital".to_string(),
        moneda: "BTC".to_string(),
        saldo_inicial: Decimal::new(100, 2),
    };

    let resultado = use_case.ejecutar(cmd);
    assert!(
        resultado.is_err(),
        "Debio rechazar moneda no perteneciente al catalogo base"
    );
    let error = resultado.unwrap_err();
    assert_eq!(error.campo(), "moneda");
}

#[test]
fn test_rechazo_tipo_cuenta_invalido() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();
    let mut use_case = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");

    let cmd = CrearCuentaCmd {
        nombre: "Cuenta Inversion".to_string(),
        tipo: "fondo_mutuo".to_string(),
        moneda: "USD".to_string(),
        saldo_inicial: Decimal::new(5000, 2),
    };

    let resultado = use_case.ejecutar(cmd);
    assert!(
        resultado.is_err(),
        "Debio rechazar tipo de cuenta no soportado"
    );
    let error = resultado.unwrap_err();
    assert_eq!(error.campo(), "tipo");
}

#[test]
fn test_rechazo_saldo_inicial_negativo() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();
    let mut use_case = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");

    let cmd = CrearCuentaCmd {
        nombre: "Cuenta Descubierta".to_string(),
        tipo: "banco".to_string(),
        moneda: "USD".to_string(),
        saldo_inicial: Decimal::new(-1000, 2),
    };

    let resultado = use_case.ejecutar(cmd);
    assert!(
        resultado.is_err(),
        "Debio rechazar saldo inicial estrictamente negativo"
    );
    let error = resultado.unwrap_err();
    assert_eq!(error.campo(), "saldo_inicial");
}

#[test]
fn test_rechazo_saldo_inicial_con_decimales_excesivos() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();
    let mut use_case = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");

    let cmd = CrearCuentaCmd {
        nombre: "Saldo Fraccionario".to_string(),
        tipo: "banco".to_string(),
        moneda: "USD".to_string(),
        saldo_inicial: Decimal::new(10555, 3),
    };

    let resultado = use_case.ejecutar(cmd);
    assert!(
        resultado.is_err(),
        "Debio rechazar monto con mas de 2 decimales para USD (INV-03)"
    );
    let error = resultado.unwrap_err();
    assert_eq!(error.campo(), "saldo_inicial");
}

#[test]
fn test_creacion_tres_cuentas_requeridas_por_especificacion() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();
    let mut use_case = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");

    let c1 = use_case.ejecutar(CrearCuentaCmd {
        nombre: "Efectivo Bolivares".to_string(),
        tipo: "efectivo".to_string(),
        moneda: "VES".to_string(),
        saldo_inicial: Decimal::new(50000, 2),
    });
    assert!(c1.is_ok());

    let c2 = use_case.ejecutar(CrearCuentaCmd {
        nombre: "Cuenta Dolares Banco".to_string(),
        tipo: "banco".to_string(),
        moneda: "USD".to_string(),
        saldo_inicial: Decimal::new(30000, 2),
    });
    assert!(c2.is_ok());

    let c3 = use_case.ejecutar(CrearCuentaCmd {
        nombre: "Billetera USDT".to_string(),
        tipo: "billetera_digital".to_string(),
        moneda: "USDT".to_string(),
        saldo_inicial: Decimal::new(15025, 2),
    });
    assert!(c3.is_ok());

    assert_eq!(repo.eventos.len(), 3);
}

#[test]
fn test_listar_cuentas_orden_alfabetico_y_subtotales_independientes() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();

    {
        let mut crear =
            CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
        crear
            .ejecutar(CrearCuentaCmd {
                nombre: "Zelle Personal".to_string(),
                tipo: "billetera_digital".to_string(),
                moneda: "USD".to_string(),
                saldo_inicial: Decimal::new(15000, 2),
            })
            .unwrap();

        crear
            .ejecutar(CrearCuentaCmd {
                nombre: "Ahorro Banesco".to_string(),
                tipo: "banco".to_string(),
                moneda: "VES".to_string(),
                saldo_inicial: Decimal::new(800000, 2),
            })
            .unwrap();

        crear
            .ejecutar(CrearCuentaCmd {
                nombre: "Binance USDT".to_string(),
                tipo: "billetera_digital".to_string(),
                moneda: "USDT".to_string(),
                saldo_inicial: Decimal::new(7550, 2),
            })
            .unwrap();

        crear
            .ejecutar(CrearCuentaCmd {
                nombre: "Efectivo USD".to_string(),
                tipo: "efectivo".to_string(),
                moneda: "USD".to_string(),
                saldo_inicial: Decimal::new(5000, 2),
            })
            .unwrap();
    }

    let listar = ListarCuentasUseCase::nuevo(&repo);
    let resumen = listar
        .ejecutar()
        .expect("La consulta de cuentas debe ser exitosa");

    assert_eq!(resumen.cuentas.len(), 4);
    assert_eq!(resumen.cuentas[0].nombre, "Ahorro Banesco");
    assert_eq!(resumen.cuentas[1].nombre, "Binance USDT");
    assert_eq!(resumen.cuentas[2].nombre, "Efectivo USD");
    assert_eq!(resumen.cuentas[3].nombre, "Zelle Personal");

    assert_eq!(
        resumen.subtotales.len(),
        3,
        "Debe haber exactamente 3 subtotales por moneda sin mezclar (INV-02)"
    );

    let sub_usd = resumen
        .subtotales
        .iter()
        .find(|s| s.moneda == "USD")
        .expect("Subtotal USD ausente");
    assert_eq!(sub_usd.total, Decimal::new(20000, 2));
    assert_eq!(sub_usd.simbolo, "$");

    let sub_ves = resumen
        .subtotales
        .iter()
        .find(|s| s.moneda == "VES")
        .expect("Subtotal VES ausente");
    assert_eq!(sub_ves.total, Decimal::new(800000, 2));
    assert_eq!(sub_ves.simbolo, "Bs.");

    let sub_usdt = resumen
        .subtotales
        .iter()
        .find(|s| s.moneda == "USDT")
        .expect("Subtotal USDT ausente");
    assert_eq!(sub_usdt.total, Decimal::new(7550, 2));
    assert_eq!(sub_usdt.simbolo, "USDT");
}

#[test]
fn test_listar_cuentas_idempotencia_eventos_duplicados() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();

    {
        let mut crear =
            CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
        crear
            .ejecutar(CrearCuentaCmd {
                nombre: "Cuenta Idempotente".to_string(),
                tipo: "banco".to_string(),
                moneda: "USD".to_string(),
                saldo_inicial: Decimal::new(10000, 2),
            })
            .unwrap();
    }

    assert_eq!(repo.eventos.len(), 1);
    let evento_duplicado = repo.eventos[0].clone();
    repo.eventos.push(evento_duplicado);
    assert_eq!(
        repo.eventos.len(),
        2,
        "El log contiene deliberadamente el mismo evento repetido"
    );

    let listar = ListarCuentasUseCase::nuevo(&repo);
    let resumen = listar.ejecutar().expect("La proyeccion debe ser exitosa");

    assert_eq!(
        resumen.cuentas.len(),
        1,
        "Aplicar dos veces el evento no debe duplicar cuentas (INV-13)"
    );
    assert_eq!(
        resumen.cuentas[0].saldo_actual,
        Decimal::new(10000, 2),
        "No debe multiplicar saldos"
    );

    let sub_usd = resumen
        .subtotales
        .iter()
        .find(|s| s.moneda == "USD")
        .unwrap();
    assert_eq!(
        sub_usd.total,
        Decimal::new(10000, 2),
        "El subtotal no debe duplicarse"
    );
}

#[test]
fn test_registrar_ingreso_y_gasto_exitoso() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();

    // Crear cuenta
    let cuenta = {
        let mut crear =
            CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
        crear
            .ejecutar(CrearCuentaCmd {
                nombre: "Cuenta Principal USD".to_string(),
                tipo: "banco".to_string(),
                moneda: "USD".to_string(),
                saldo_inicial: Decimal::new(100000, 2), // $1000.00
            })
            .unwrap()
    };

    // Registrar ingreso (RF-LIB-03)
    let mut reg_mov =
        RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
    let ingreso_dto = reg_mov
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta.id.clone(),
            tipo_movimiento: "Ingreso".to_string(),
            monto: Decimal::new(25000, 2), // $250.00
            moneda: "USD".to_string(),
            categoria_id: "cat-salario".to_string(),
            descripcion: "Pago quincena".to_string(),
            fecha: NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
        })
        .expect("El registro del ingreso debe ser exitoso");

    assert_eq!(ingreso_dto.tipo, "Ingreso");
    assert_eq!(ingreso_dto.monto_vigente, Decimal::new(25000, 2));
    assert_eq!(ingreso_dto.categoria_id, "cat-salario");
    assert_eq!(ingreso_dto.categoria_nombre, "Salario / Ingresos Laborales");

    // Registrar gasto (RF-LIB-04)
    let gasto_dto = reg_mov
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta.id.clone(),
            tipo_movimiento: "Gasto".to_string(),
            monto: Decimal::new(7500, 2), // $75.00
            moneda: "USD".to_string(),
            categoria_id: "cat-alim".to_string(),
            descripcion: "Almuerzo de trabajo".to_string(),
            fecha: NaiveDate::from_ymd_opt(2026, 10, 16).unwrap(),
        })
        .expect("El registro del gasto debe ser exitoso");

    assert_eq!(gasto_dto.tipo, "Gasto");
    assert_eq!(gasto_dto.monto_vigente, Decimal::new(7500, 2));
    assert_eq!(gasto_dto.categoria_id, "cat-alim");
    assert_eq!(gasto_dto.categoria_nombre, "Alimentación");

    // Verificar proyección de saldo con ObtenerDetalleCuenta (RF-LIB-09, INV-05)
    let detalle_uc = ObtenerDetalleCuentaUseCase::nuevo(&repo);
    let detalle = detalle_uc
        .ejecutar(&cuenta.id)
        .expect("Detalle de cuenta exitoso");

    // Saldo: 1000 + 250 - 75 = 1175.00 con desglose de composición (INV-18)
    assert_eq!(detalle.saldo_actual, Decimal::new(117500, 2));
    assert_eq!(detalle.saldo_inicial, Decimal::new(100000, 2));
    assert_eq!(detalle.total_ingresos, Decimal::new(25000, 2));
    assert_eq!(detalle.total_gastos, Decimal::new(7500, 2));
    assert_eq!(detalle.total_ajustes, Decimal::ZERO);
    assert_eq!(detalle.movimientos.len(), 2);
}

#[test]
fn test_rechazo_movimiento_monto_cero_o_negativo() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();

    let cuenta = {
        let mut crear =
            CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
        crear
            .ejecutar(CrearCuentaCmd {
                nombre: "Cuenta USD".to_string(),
                tipo: "banco".to_string(),
                moneda: "USD".to_string(),
                saldo_inicial: Decimal::new(100000, 2),
            })
            .unwrap()
    };

    let mut reg_mov =
        RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");

    // Monto cero
    let err_cero = reg_mov.ejecutar(RegistrarMovimientoCmd {
        cuenta_id: cuenta.id.clone(),
        tipo_movimiento: "Ingreso".to_string(),
        monto: Decimal::ZERO,
        moneda: "USD".to_string(),
        categoria_id: "cat-salario".to_string(),
        descripcion: "Cero".to_string(),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
    });
    assert!(matches!(err_cero, Err(ErrorAplicacion::Validacion { campo, .. }) if campo == "monto"));

    // Monto negativo
    let err_negativo = reg_mov.ejecutar(RegistrarMovimientoCmd {
        cuenta_id: cuenta.id.clone(),
        tipo_movimiento: "Gasto".to_string(),
        monto: Decimal::new(-5000, 2),
        moneda: "USD".to_string(),
        categoria_id: "comida".to_string(),
        descripcion: "Negativo".to_string(),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
    });
    assert!(
        matches!(err_negativo, Err(ErrorAplicacion::Validacion { campo, .. }) if campo == "monto")
    );
}

#[test]
fn test_rechazo_movimiento_moneda_distinta() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();

    let cuenta = {
        let mut crear =
            CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
        crear
            .ejecutar(CrearCuentaCmd {
                nombre: "Cuenta en USD".to_string(),
                tipo: "banco".to_string(),
                moneda: "USD".to_string(),
                saldo_inicial: Decimal::new(100000, 2),
            })
            .unwrap()
    };

    let mut reg_mov =
        RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
    let err = reg_mov.ejecutar(RegistrarMovimientoCmd {
        cuenta_id: cuenta.id.clone(),
        tipo_movimiento: "Ingreso".to_string(),
        monto: Decimal::new(10000, 2),
        moneda: "EUR".to_string(), // Moneda incompatible (INV-02)
        categoria_id: "cat-salario".to_string(),
        descripcion: "Intento en EUR".to_string(),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
    });

    assert!(matches!(
        err,
        Err(ErrorAplicacion::Dominio(
            ErrorDominio::MonedasDistintas { .. }
        ))
    ));
}

#[test]
fn test_corregir_movimiento_delta_positivo_gasto() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();

    // Cuenta con saldo inicial $1,000.00
    let cuenta = {
        let mut crear =
            CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
        crear
            .ejecutar(CrearCuentaCmd {
                nombre: "Banesco USD".to_string(),
                tipo: "banco".to_string(),
                moneda: "USD".to_string(),
                saldo_inicial: Decimal::new(100000, 2),
            })
            .unwrap()
    };

    // Registrar gasto original de $500.00 (saldo queda en $500.00)
    let mut reg_mov =
        RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
    let gasto = reg_mov
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta.id.clone(),
            tipo_movimiento: "Gasto".to_string(),
            monto: Decimal::new(50000, 2), // $500.00
            moneda: "USD".to_string(),
            categoria_id: "cat-alim".to_string(),
            descripcion: "Compra supermercado".to_string(),
            fecha: NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
        })
        .unwrap();

    // Corregir gasto de $500.00 a $50.00 (Sección 2.2 del enunciado: delta = +$450.00)
    let mut corregir_uc =
        CorregirMovimientoUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
    let corregido = corregir_uc
        .ejecutar(CorregirMovimientoCmd {
            cuenta_id: cuenta.id.clone(),
            movimiento_original_id: gasto.id.clone(),
            nuevo_monto: Decimal::new(5000, 2), // $50.00
            nueva_categoria_id: None,
            nueva_descripcion: Some("Corrección: fue $50 no $500".to_string()),
            nueva_fecha: None,
        })
        .expect("La corrección debe ser exitosa");

    assert_eq!(corregido.monto_vigente, Decimal::new(5000, 2));
    assert!(corregido.corregido);
    assert_eq!(corregido.descripcion, "Corrección: fue $50 no $500");

    // Verificar en el log de eventos la presencia de MovimientoCorregido con delta +450.00
    let eventos = repo.listar_eventos().unwrap();
    let evento_correccion = eventos
        .iter()
        .find_map(|e| {
            if let EventoLibro::MovimientoCorregido(c) = e {
                Some(c)
            } else {
                None
            }
        })
        .expect("Debe existir el evento MovimientoCorregido en el log");

    assert_eq!(
        evento_correccion.monto_ajuste.cantidad,
        Decimal::new(45000, 2),
        "Delta de ajuste debe ser +$450.00"
    );
    assert_eq!(
        evento_correccion.nuevo_monto_vigente.cantidad,
        Decimal::new(5000, 2)
    );

    // Verificar proyección de saldo (INV-05): Saldo inicial ($1,000) - $500 + $450 = $950.00
    let detalle_uc = ObtenerDetalleCuentaUseCase::nuevo(&repo);
    let detalle = detalle_uc.ejecutar(&cuenta.id).unwrap();

    assert_eq!(
        detalle.saldo_actual,
        Decimal::new(95000, 2),
        "El saldo final corregido debe ser exactamente $950.00"
    );
    assert_eq!(
        detalle.movimientos.len(),
        2,
        "Debe haber 1 movimiento original y 1 ajuste"
    );
    assert!(detalle
        .movimientos
        .iter()
        .any(|m| m.corregido && m.monto_vigente == Decimal::new(5000, 2)));
    assert!(detalle
        .movimientos
        .iter()
        .any(|m| m.tipo == "Ajuste" && m.monto_vigente == Decimal::new(45000, 2)));
}

#[test]
fn test_corregir_movimiento_delta_positivo_ingreso() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();

    // Cuenta con saldo inicial $1,000.00
    let cuenta = {
        let mut crear =
            CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
        crear
            .ejecutar(CrearCuentaCmd {
                nombre: "Ahorros USD".to_string(),
                tipo: "banco".to_string(),
                moneda: "USD".to_string(),
                saldo_inicial: Decimal::new(100000, 2),
            })
            .unwrap()
    };

    // Registrar ingreso original de $200.00
    let mut reg_mov =
        RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
    let ingreso = reg_mov
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta.id.clone(),
            tipo_movimiento: "Ingreso".to_string(),
            monto: Decimal::new(20000, 2), // $200.00
            moneda: "USD".to_string(),
            categoria_id: "cat-salario".to_string(),
            descripcion: "Bono inicial".to_string(),
            fecha: NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
        })
        .unwrap();

    // Corregir ingreso a $300.00 (delta = +$100.00)
    let mut corregir_uc =
        CorregirMovimientoUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
    corregir_uc
        .ejecutar(CorregirMovimientoCmd {
            cuenta_id: cuenta.id.clone(),
            movimiento_original_id: ingreso.id.clone(),
            nuevo_monto: Decimal::new(30000, 2), // $300.00
            nueva_categoria_id: None,
            nueva_descripcion: None,
            nueva_fecha: None,
        })
        .unwrap();

    // Verificar proyección de saldo: $1,000 + $200 + $100 = $1,300.00
    let detalle_uc = ObtenerDetalleCuentaUseCase::nuevo(&repo);
    let detalle = detalle_uc.ejecutar(&cuenta.id).unwrap();

    assert_eq!(
        detalle.saldo_actual,
        Decimal::new(130000, 2),
        "Saldo debe ser $1,300.00"
    );
    assert_eq!(
        detalle.movimientos.len(),
        2,
        "Debe haber 1 ingreso original y 1 ajuste"
    );
    assert!(detalle
        .movimientos
        .iter()
        .any(|m| m.tipo == "Ingreso" && m.corregido && m.monto_vigente == Decimal::new(30000, 2)));
    assert!(detalle
        .movimientos
        .iter()
        .any(|m| m.tipo == "Ajuste" && m.monto_vigente == Decimal::new(10000, 2)));
}

#[test]
fn test_catalogo_categorias_base_y_personalizadas() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();

    // 1. Listar inicial (debe contener 11 de base)
    {
        let listar_uc = ListarCategoriasUseCase::nuevo(&repo);
        let cats_inicial = listar_uc.ejecutar().unwrap();
        assert_eq!(
            cats_inicial.len(),
            11,
            "Debe contener exactamente las 11 categorías de fábrica"
        );
    }

    // 2. Crear categoría personalizada (RF-LIB-07)
    {
        let mut crear_cat =
            CrearCategoriaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
        let cat_creada = crear_cat
            .ejecutar(CrearCategoriaCmd {
                nombre: "Consultoría Externa".to_string(),
            })
            .expect("Creación de categoría válida");

        assert_eq!(cat_creada.nombre, "Consultoría Externa");
        assert!(cat_creada.es_personalizada);
    }

    // 3. Listar de nuevo: ahora son 12
    {
        let listar_uc = ListarCategoriasUseCase::nuevo(&repo);
        let cats_actual = listar_uc.ejecutar().unwrap();
        assert_eq!(cats_actual.len(), 12);
        assert!(cats_actual
            .iter()
            .any(|c| c.nombre == "Consultoría Externa" && c.es_personalizada));
    }

    // 4. Intentar duplicar categoría base existente (case-insensitive) -> Rechazo
    {
        let mut crear_cat =
            CrearCategoriaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
        let err_duplicado_base = crear_cat.ejecutar(CrearCategoriaCmd {
            nombre: "alimentación".to_string(), // ya existe "Alimentación"
        });
        assert!(err_duplicado_base.is_err());

        // 5. Intentar duplicar categoría personalizada existente (case-insensitive) -> Rechazo
        let err_duplicado_pers = crear_cat.ejecutar(CrearCategoriaCmd {
            nombre: "consultoría externa".to_string(),
        });
        assert!(err_duplicado_pers.is_err());
    }
}

#[test]
fn test_listar_cuentas_refleja_saldo_actual_con_movimientos_y_ajustes() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();

    // 1. Crear cuenta con 500 Bs
    let cuenta_dto = {
        let mut crear = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "test");
        crear
            .ejecutar(CrearCuentaCmd {
                nombre: "Cuenta Banesco".to_string(),
                tipo: "banco".to_string(),
                moneda: "VES".to_string(),
                saldo_inicial: Decimal::new(50000, 2), // 500.00 Bs
            })
            .unwrap()
    };

    // 2. Registrar gasto de 200 Bs
    {
        let mut reg = RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &generador, "test");
        reg.ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta_dto.id.clone(),
            tipo_movimiento: "Gasto".to_string(),
            monto: Decimal::new(20000, 2), // 200.00 Bs
            moneda: "VES".to_string(),
            categoria_id: "cat-alim".to_string(),
            descripcion: "Almuerzo".to_string(),
            fecha: chrono::NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
        })
        .unwrap();
    }

    // 3. Listar cuentas: saldo actual debe ser 300 Bs (no 500 Bs) y subtotal debe ser 300 Bs
    let listar = ListarCuentasUseCase::nuevo(&repo);
    let resumen = listar.ejecutar().unwrap();

    assert_eq!(resumen.cuentas.len(), 1);
    assert_eq!(resumen.cuentas[0].saldo_inicial, Decimal::new(50000, 2));
    assert_eq!(
        resumen.cuentas[0].saldo_actual,
        Decimal::new(30000, 2),
        "El saldo actual en listar cuentas debe reflejar los gastos"
    );

    let sub_ves = resumen
        .subtotales
        .iter()
        .find(|s| s.moneda == "VES")
        .unwrap();
    assert_eq!(
        sub_ves.total,
        Decimal::new(30000, 2),
        "El subtotal por moneda debe reflejar el saldo actual"
    );
}

#[test]
fn test_corregir_movimiento_a_cero_para_anular_compensando_totalmente() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();

    let cuenta = {
        let mut crear =
            CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
        crear
            .ejecutar(CrearCuentaCmd {
                nombre: "Cuenta Ahorro".to_string(),
                tipo: "banco".to_string(),
                moneda: "USD".to_string(),
                saldo_inicial: Decimal::new(100000, 2), // $1,000.00
            })
            .unwrap()
    };

    // Registrar gasto de $200.00 anotado por error
    let mut reg_mov =
        RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
    let gasto = reg_mov
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: cuenta.id.clone(),
            tipo_movimiento: "Gasto".to_string(),
            monto: Decimal::new(20000, 2),
            moneda: "USD".to_string(),
            categoria_id: "cat-alim".to_string(),
            descripcion: "Duplicado".to_string(),
            fecha: NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
        })
        .unwrap();

    // Corregir a 0 porque no debió existir (Sección 2.2)
    let mut corregir_uc =
        CorregirMovimientoUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
    corregir_uc
        .ejecutar(CorregirMovimientoCmd {
            cuenta_id: cuenta.id.clone(),
            movimiento_original_id: gasto.id.clone(),
            nuevo_monto: Decimal::ZERO,
            nueva_categoria_id: None,
            nueva_descripcion: None,
            nueva_fecha: None,
        })
        .unwrap();

    // El saldo vuelve a $1,000.00
    let detalle_uc = ObtenerDetalleCuentaUseCase::nuevo(&repo);
    let detalle = detalle_uc.ejecutar(&cuenta.id).unwrap();

    assert_eq!(detalle.saldo_actual, Decimal::new(100000, 2));
    assert_eq!(detalle.movimientos.len(), 2);
    let orig = detalle
        .movimientos
        .iter()
        .find(|m| m.id == gasto.id)
        .unwrap();
    assert!(orig.corregido);
    assert_eq!(orig.monto_vigente, Decimal::ZERO);
    let ajuste = detalle
        .movimientos
        .iter()
        .find(|m| m.tipo == "Ajuste")
        .unwrap();
    assert_eq!(ajuste.monto_vigente, Decimal::new(20000, 2)); // Delta diferencial +$200.00 que compensa el gasto
}

#[test]
fn test_rechazo_movimiento_fecha_futura() {
    let mut repo = RepositorioEnMemoriaFake::default();
    let reloj = RelojFijo(Utc::now());
    let gen_id = GeneradorIdSecuencial::nuevo();

    let mut crear_cuenta_uc = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &gen_id, "test_disp");
    let cuenta = crear_cuenta_uc
        .ejecutar(CrearCuentaCmd {
            nombre: "Efectivo".into(),
            tipo: "efectivo".into(),
            moneda: "USD".into(),
            saldo_inicial: Decimal::new(10000, 2),
        })
        .unwrap();

    let mut registrar_mov_uc =
        RegistrarMovimientoUseCase::nuevo(&mut repo, &reloj, &gen_id, "test_disp");

    let fecha_futura = reloj.ahora().date_naive().succ_opt().unwrap();
    let res = registrar_mov_uc.ejecutar(RegistrarMovimientoCmd {
        cuenta_id: cuenta.id,
        tipo_movimiento: "Gasto".into(),
        monto: Decimal::new(5000, 2),
        moneda: "USD".into(),
        categoria_id: "alimentacion".into(),
        descripcion: "Almuerzo futuro".into(),
        fecha: fecha_futura,
    });

    match res {
        Err(ErrorAplicacion::Validacion { campo, mensaje }) => {
            assert_eq!(campo, "fecha");
            assert!(mensaje.contains("futura"));
        }
        _ => panic!("Debe rechazar movimiento con fecha futura"),
    }
}
