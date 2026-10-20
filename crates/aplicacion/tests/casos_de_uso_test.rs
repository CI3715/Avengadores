use std::sync::Mutex;
use chrono::{DateTime, TimeZone, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use aplicacion::casos_de_uso::{
    CrearCuentaCmd, CrearCuentaUseCase, ListarCuentasUseCase, ListarMonedasUseCase,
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
            match evento {
                EventoLibro::CuentaCreada(cuenta) => {
                    if cuenta.nombre.trim().to_lowercase() == nombre_normalizado {
                        return Ok(true);
                    }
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
    let reloj = RelojFijo(Utc.with_ymd_and_hms(2026, 10, 15, 12, 0, 0).unwrap());
    let generador = GeneradorIdSecuencial::nuevo();
    (repo, reloj, generador)
}

#[test]
fn test_listar_monedas_catalogo_base() {
    let use_case = ListarMonedasUseCase::nuevo();
    let monedas = use_case.ejecutar();

    assert!(monedas.len() >= 4, "El catalogo base debe incluir al menos VES, USD, EUR y USDT");
    let codigos: Vec<_> = monedas.iter().map(|m| m.codigo.as_str()).collect();
    assert!(codigos.contains(&"VES"), "Debe incluir moneda VES");
    assert!(codigos.contains(&"USD"), "Debe incluir moneda USD");
    assert!(codigos.contains(&"EUR"), "Debe incluir moneda EUR");
    assert!(codigos.contains(&"USDT"), "Debe incluir moneda USDT");

    for moneda in &monedas {
        assert_eq!(moneda.decimales, 2, "La moneda {} debe operar con 2 decimales", moneda.codigo);
        assert!(!moneda.simbolo.is_empty(), "La moneda {} debe tener simbolo definido", moneda.codigo);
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
    assert!(resultado.is_ok(), "La creacion de cuenta valida debio ser exitosa");

    let dto = resultado.unwrap();
    assert_eq!(dto.nombre, "Cuenta Nomina Banesco");
    assert_eq!(dto.tipo, "banco");
    assert_eq!(dto.moneda, "VES");
    assert_eq!(dto.simbolo_moneda, "Bs.");
    assert_eq!(dto.saldo_inicial, Decimal::new(125050, 2));
    assert_eq!(dto.saldo_actual, Decimal::new(125050, 2));

    assert_eq!(repo.eventos.len(), 1, "Debio persistirse exactamente un evento CuentaCreada");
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
        assert!(resultado.is_err(), "Se debio rechazar el nombre en blanco: '{}'", nombre);
        let error = resultado.unwrap_err();
        assert_eq!(error.campo(), "nombre", "El error debe senalar explicitamente al campo 'nombre'");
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
    assert!(resultado.is_err(), "Debio rechazar nombre duplicado insensible a mayusculas/minusculas");
    let error = resultado.unwrap_err();
    assert_eq!(error.campo(), "nombre");
    assert!(matches!(error, ErrorAplicacion::Dominio(ErrorDominio::NombreDuplicado { .. })));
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
    assert!(resultado.is_err(), "Debio rechazar moneda no perteneciente al catalogo base");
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
    assert!(resultado.is_err(), "Debio rechazar tipo de cuenta no soportado");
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
    assert!(resultado.is_err(), "Debio rechazar saldo inicial estrictamente negativo");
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
    assert!(resultado.is_err(), "Debio rechazar monto con mas de 2 decimales para USD (INV-03)");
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
        let mut crear = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
        crear.ejecutar(CrearCuentaCmd {
            nombre: "Zelle Personal".to_string(),
            tipo: "billetera_digital".to_string(),
            moneda: "USD".to_string(),
            saldo_inicial: Decimal::new(15000, 2),
        }).unwrap();

        crear.ejecutar(CrearCuentaCmd {
            nombre: "Ahorro Banesco".to_string(),
            tipo: "banco".to_string(),
            moneda: "VES".to_string(),
            saldo_inicial: Decimal::new(800000, 2),
        }).unwrap();

        crear.ejecutar(CrearCuentaCmd {
            nombre: "Binance USDT".to_string(),
            tipo: "billetera_digital".to_string(),
            moneda: "USDT".to_string(),
            saldo_inicial: Decimal::new(7550, 2),
        }).unwrap();

        crear.ejecutar(CrearCuentaCmd {
            nombre: "Efectivo USD".to_string(),
            tipo: "efectivo".to_string(),
            moneda: "USD".to_string(),
            saldo_inicial: Decimal::new(5000, 2),
        }).unwrap();
    }

    let listar = ListarCuentasUseCase::nuevo(&repo);
    let resumen = listar.ejecutar().expect("La consulta de cuentas debe ser exitosa");

    assert_eq!(resumen.cuentas.len(), 4);
    assert_eq!(resumen.cuentas[0].nombre, "Ahorro Banesco");
    assert_eq!(resumen.cuentas[1].nombre, "Binance USDT");
    assert_eq!(resumen.cuentas[2].nombre, "Efectivo USD");
    assert_eq!(resumen.cuentas[3].nombre, "Zelle Personal");

    assert_eq!(resumen.subtotales.len(), 3, "Debe haber exactamente 3 subtotales por moneda sin mezclar (INV-02)");

    let sub_usd = resumen.subtotales.iter().find(|s| s.moneda == "USD").expect("Subtotal USD ausente");
    assert_eq!(sub_usd.total, Decimal::new(20000, 2));
    assert_eq!(sub_usd.simbolo, "$");

    let sub_ves = resumen.subtotales.iter().find(|s| s.moneda == "VES").expect("Subtotal VES ausente");
    assert_eq!(sub_ves.total, Decimal::new(800000, 2));
    assert_eq!(sub_ves.simbolo, "Bs.");

    let sub_usdt = resumen.subtotales.iter().find(|s| s.moneda == "USDT").expect("Subtotal USDT ausente");
    assert_eq!(sub_usdt.total, Decimal::new(7550, 2));
    assert_eq!(sub_usdt.simbolo, "USDT");
}

#[test]
fn test_listar_cuentas_idempotencia_eventos_duplicados() {
    let (mut repo, reloj, generador) = crear_entorno_prueba();

    {
        let mut crear = CrearCuentaUseCase::nuevo(&mut repo, &reloj, &generador, "dispositivo-test");
        crear.ejecutar(CrearCuentaCmd {
            nombre: "Cuenta Idempotente".to_string(),
            tipo: "banco".to_string(),
            moneda: "USD".to_string(),
            saldo_inicial: Decimal::new(10000, 2),
        }).unwrap();
    }

    assert_eq!(repo.eventos.len(), 1);
    let evento_duplicado = repo.eventos[0].clone();
    repo.eventos.push(evento_duplicado);
    assert_eq!(repo.eventos.len(), 2, "El log contiene deliberadamente el mismo evento repetido");

    let listar = ListarCuentasUseCase::nuevo(&repo);
    let resumen = listar.ejecutar().expect("La proyeccion debe ser exitosa");

    assert_eq!(resumen.cuentas.len(), 1, "Aplicar dos veces el evento no debe duplicar cuentas (INV-13)");
    assert_eq!(resumen.cuentas[0].saldo_actual, Decimal::new(10000, 2), "No debe multiplicar saldos");

    let sub_usd = resumen.subtotales.iter().find(|s| s.moneda == "USD").unwrap();
    assert_eq!(sub_usd.total, Decimal::new(10000, 2), "El subtotal no debe duplicarse");
}
