use std::str::FromStr;

use aplicacion::{
    casos_de_uso::{
        AplicarCuotaDeGrupoDto, AplicarCuotaDeGrupoUseCase, CorregirMovimientoCmd,
        CorregirMovimientoUseCase, ObtenerDetalleCuentaUseCase,
    },
    errores::ErrorAplicacion,
    puertos::{RepositorioLibro, RepositorioSincronizacion},
};
use chrono::{NaiveDate, TimeZone, Utc};
use dominio::{
    CodigoMoneda, CuentaCreada, ErrorDominio, EventoLibro, GastoDeGrupoAplicado, Monto, TipoCuenta,
};
use infraestructura::{GeneradorIdUuid, RelojSistema, RepositorioSqlite};
use rust_decimal::Decimal;
use uuid::Uuid;

fn decimal(valor: &str) -> Decimal {
    Decimal::from_str(valor).unwrap()
}

fn fecha() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, 10).unwrap()
}

fn preparar() -> (RepositorioSqlite, Uuid) {
    let mut repo = RepositorioSqlite::abrir_en_memoria().unwrap();
    let cuenta_id = Uuid::new_v4();

    repo.guardar_evento(&EventoLibro::CuentaCreada(CuentaCreada {
        id: Uuid::new_v4(),
        cuenta_id,
        nombre: "Efectivo USD".into(),
        tipo: TipoCuenta::Efectivo,
        moneda: CodigoMoneda::USD,
        saldo_inicial: decimal("200.00"),
        fecha_contable: None,
        timestamp: Utc.with_ymd_and_hms(2026, 11, 1, 0, 0, 0).unwrap(),
        dispositivo_origen: "prueba".into(),
    }))
    .unwrap();

    (repo, cuenta_id)
}

fn cuota(cuenta_id: Uuid) -> AplicarCuotaDeGrupoDto {
    AplicarCuotaDeGrupoDto {
        evento_servidor_id: "evento-hotel-beto".into(),
        usuario_id: "beto".into(),
        grupo_id: "grupo-merida".into(),
        gasto_id: "gasto-hotel".into(),
        nombre_grupo: "Viaje a Mérida".into(),
        concepto: "Hotel".into(),
        cuenta_id,
        moneda: "USD".into(),
        monto: decimal("33.33"),
        fecha: fecha(),
        incluye_redondeo: false,
        categoria_id: None,
    }
}

fn aplicar(
    repo: &mut RepositorioSqlite,
    anterior: i64,
    nuevo: i64,
    cuotas: &[AplicarCuotaDeGrupoDto],
) -> Result<usize, ErrorAplicacion> {
    AplicarCuotaDeGrupoUseCase::nuevo(repo, &RelojSistema, &GeneradorIdUuid, "prueba")
        .ejecutar("beto", anterior, nuevo, cuotas)
}

fn contar_cuotas(repo: &RepositorioSqlite) -> usize {
    repo.listar_eventos()
        .unwrap()
        .iter()
        .filter(|evento| matches!(evento, EventoLibro::GastoDeGrupoAplicado(_)))
        .count()
}

#[test]
fn aplicar_repetir_y_reiniciar_cursor_conserva_saldo() {
    let (mut repo, cuenta_id) = preparar();
    let datos = cuota(cuenta_id);

    assert_eq!(
        aplicar(&mut repo, 0, 1, std::slice::from_ref(&datos)).unwrap(),
        1
    );
    assert_eq!(repo.obtener_cursor("beto").unwrap(), 1);

    for _ in 0..3 {
        assert_eq!(
            aplicar(&mut repo, 1, 1, std::slice::from_ref(&datos)).unwrap(),
            0
        );
    }

    repo.guardar_lote_con_cursor("beto", 1, 0, &[]).unwrap();
    assert_eq!(repo.obtener_cursor("beto").unwrap(), 0);
    assert_eq!(aplicar(&mut repo, 0, 1, &[datos]).unwrap(), 0);
    assert_eq!(contar_cuotas(&repo), 1);

    let detalle = ObtenerDetalleCuentaUseCase::nuevo(&repo)
        .ejecutar(&cuenta_id.to_string())
        .unwrap();

    assert_eq!(detalle.saldo_actual, decimal("166.67"));
    assert_eq!(detalle.total_gastos, decimal("33.33"));
    assert_eq!(detalle.movimientos.len(), 1);
    assert_eq!(detalle.movimientos[0].categoria_id, "gasto_de_grupo");
    assert_eq!(detalle.movimientos[0].descripcion, "Viaje a Mérida · Hotel");

    let saldos = repo.obtener_saldos_cuentas_a_fecha(fecha()).unwrap();
    assert_eq!(saldos[0].1, decimal("166.67"));
}

#[test]
fn duplicado_dentro_del_lote_se_aplica_una_vez() {
    let (mut repo, cuenta_id) = preparar();
    let datos = cuota(cuenta_id);

    assert_eq!(
        aplicar(&mut repo, 0, 2, &[datos.clone(), datos]).unwrap(),
        1,
    );
    assert_eq!(contar_cuotas(&repo), 1);
    assert_eq!(repo.obtener_cursor("beto").unwrap(), 2);
}

#[test]
fn corregir_gasto_de_grupo_devuelve_error_formal() {
    let (mut repo, cuenta_id) = preparar();
    aplicar(&mut repo, 0, 1, &[cuota(cuenta_id)]).unwrap();

    let movimiento_id = repo
        .listar_eventos()
        .unwrap()
        .iter()
        .find_map(|evento| match evento {
            EventoLibro::GastoDeGrupoAplicado(gasto) => Some(gasto.id),
            _ => None,
        })
        .unwrap();

    let resultado =
        CorregirMovimientoUseCase::nuevo(&mut repo, &RelojSistema, &GeneradorIdUuid, "prueba")
            .ejecutar(CorregirMovimientoCmd {
                cuenta_id: cuenta_id.to_string(),
                movimiento_original_id: movimiento_id.to_string(),
                nuevo_monto: decimal("10.00"),
                nueva_categoria_id: None,
                nueva_descripcion: None,
                nueva_fecha: None,
            });

    assert!(matches!(
        resultado,
        Err(ErrorAplicacion::Dominio(
            ErrorDominio::MovimientoDeGrupoNoEditable
        ))
    ));
    assert_eq!(contar_cuotas(&repo), 1);
}

#[test]
fn cuota_invalida_revierte_lote_y_no_avanza_cursor() {
    for caso in ["moneda", "cuenta", "usuario", "monto"] {
        let (mut repo, cuenta_id) = preparar();
        let primera = cuota(cuenta_id);
        let mut segunda = primera.clone();
        segunda.evento_servidor_id = "otro-evento".into();

        match caso {
            "moneda" => segunda.moneda = "EUR".into(),
            "cuenta" => segunda.cuenta_id = Uuid::new_v4(),
            "usuario" => segunda.usuario_id = "ana".into(),
            "monto" => segunda.monto = decimal("-1"),
            _ => unreachable!(),
        }

        assert!(aplicar(&mut repo, 0, 2, &[primera, segunda]).is_err());
        assert_eq!(contar_cuotas(&repo), 0);
        assert_eq!(repo.obtener_cursor("beto").unwrap(), 0);
    }
}

#[test]
fn fallo_sqlite_a_mitad_del_lote_hace_rollback() {
    let (mut repo, cuenta_id) = preparar();
    let id_existente = repo.listar_eventos().unwrap()[0].id();

    let primera = GastoDeGrupoAplicado {
        id: Uuid::new_v4(),
        evento_servidor_id: "evento-uno".into(),
        grupo_id: "grupo".into(),
        gasto_id: "gasto".into(),
        cuenta_id,
        monto: Monto::nuevo(decimal("10"), CodigoMoneda::USD).unwrap(),
        descripcion: "Grupo · Gasto".into(),
        fecha: fecha(),
        incluye_redondeo: false,
        categoria_id: None,
        timestamp: Utc::now(),
        dispositivo_origen: "prueba".into(),
    };

    // La segunda inserción viola la clave primaria del evento local.
    let mut segunda = primera.clone();
    segunda.id = id_existente;
    segunda.evento_servidor_id = "evento-dos".into();

    assert!(repo
        .guardar_lote_con_cursor("beto", 0, 2, &[primera, segunda],)
        .is_err());

    assert_eq!(repo.listar_eventos().unwrap().len(), 1);
    assert_eq!(repo.obtener_cursor("beto").unwrap(), 0);
    assert!(repo.eventos_servidor_aplicados("beto").unwrap().is_empty());

    // Un reintento posterior puede completar la sincronización.
    assert_eq!(aplicar(&mut repo, 0, 1, &[cuota(cuenta_id)]).unwrap(), 1);
}

#[test]
fn cursor_obsoleto_rechaza_lote_y_preserva_estado() {
    let (mut repo, cuenta_id) = preparar();
    aplicar(&mut repo, 0, 1, &[cuota(cuenta_id)]).unwrap();

    let mut otra = cuota(cuenta_id);
    otra.evento_servidor_id = "evento-cena".into();

    assert!(aplicar(&mut repo, 0, 2, &[otra]).is_err());
    assert_eq!(repo.obtener_cursor("beto").unwrap(), 1);
    assert_eq!(contar_cuotas(&repo), 1);
    assert_eq!(repo.obtener_cursor("ana").unwrap(), 0);
    assert!(repo.eventos_servidor_aplicados("ana").unwrap().is_empty());
}
