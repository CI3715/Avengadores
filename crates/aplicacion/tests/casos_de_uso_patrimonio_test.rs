use std::sync::atomic::{AtomicUsize, Ordering};

use aplicacion::{
    casos_de_uso::*,
    dtos::*,
    puertos::{GeneradorId, Reloj, RepositorioLibro},
    ErrorAplicacion,
};
use chrono::{DateTime, NaiveDate, Utc};
use dominio::EventoLibro;
use rust_decimal::Decimal;
use uuid::Uuid;

#[derive(Default)]
struct RepositorioEnMemoria {
    eventos: Vec<EventoLibro>,
}

impl RepositorioEnMemoria {
    fn nuevo() -> Self {
        Self::default()
    }
}

impl RepositorioLibro for RepositorioEnMemoria {
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion> {
        if !self.eventos.iter().any(|e| e.id() == evento.id()) {
            self.eventos.push(evento.clone());
        }

        Ok(())
    }

    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion> {
        Ok(self.eventos.clone())
    }

    fn existe_cuenta_con_nombre(&self, nombre: &str) -> Result<bool, ErrorAplicacion> {
        Ok(self.eventos.iter().any(|evento| {
            matches!(
                evento,
                EventoLibro::CuentaCreada(cuenta)
                    if cuenta.nombre.trim().to_lowercase()
                        == nombre.trim().to_lowercase()
            )
        }))
    }
}

struct Hora;

impl Reloj for Hora {
    fn ahora(&self) -> DateTime<Utc> {
        "2026-10-26T12:00:00Z".parse().unwrap()
    }
}

#[derive(Default)]
struct Ids(AtomicUsize);

impl GeneradorId for Ids {
    fn nuevo_id(&self) -> Uuid {
        Uuid::from_u128((self.0.fetch_add(1, Ordering::SeqCst) + 1) as u128)
    }
}

fn fecha() -> NaiveDate {
    Hora.ahora().date_naive()
}

fn d(valor: &str) -> Decimal {
    valor.parse().unwrap()
}

fn cuenta(repo: &mut RepositorioEnMemoria, ids: &Ids, codigo: &str, saldo: &str) -> CuentaDto {
    CrearCuentaUseCase::nuevo(repo, &Hora, ids, "test")
        .ejecutar(CrearCuentaCmd {
            nombre: format!("Cuenta {}", codigo),
            tipo: "banco".into(),
            moneda: codigo.into(),
            saldo_inicial: d(saldo),
        })
        .unwrap()
}

fn tasa(
    repo: &mut RepositorioEnMemoria,
    ids: &Ids,
    origen: &str,
    destino: &str,
    valor: &str,
) -> TasaDto {
    RegistrarTasaUseCase::nuevo(repo, &Hora, ids, "test")
        .ejecutar(RegistrarTasaDto {
            moneda_origen: origen.into(),
            moneda_destino: destino.into(),
            valor: d(valor),
            fecha: fecha(),
            fuente: "Manual".into(),
        })
        .unwrap()
}

fn base(repo: &mut RepositorioEnMemoria, ids: &Ids, codigo: &str) {
    GestionarMonedaBaseUseCase::nuevo(repo, &Hora, ids, "test")
        .cambiar(CambiarMonedaBaseDto {
            nueva_moneda_base: codigo.into(),
        })
        .unwrap();
}

fn patrimonio(repo: &RepositorioEnMemoria) -> PatrimonioDto {
    ConsultarPatrimonioUseCase::nuevo(repo)
        .con_reloj(&Hora)
        .ejecutar(None)
        .unwrap()
}

fn fixture() -> (RepositorioEnMemoria, Ids) {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();

    cuenta(&mut repo, &ids, "VES", "88700.00");
    cuenta(&mut repo, &ids, "USD", "200.00");
    cuenta(&mut repo, &ids, "USDT", "50.00");

    tasa(&mut repo, &ids, "USD", "VES", "887");
    tasa(&mut repo, &ids, "USDT", "VES", "1000");

    (repo, ids)
}

#[test]
fn patrimonio_ves_316100() {
    let (mut repo, ids) = fixture();
    base(&mut repo, &ids, "VES");

    let p = patrimonio(&repo);

    assert_eq!(p.total_consolidado, Some(d("316100.00")));
    assert_eq!(p.subtotales.len(), 3);
    assert!(p.tasa_faltante_aviso.is_none());
    assert_eq!(
        p.total_consolidado_formateado.as_deref(),
        Some("Bs. 316.100,00")
    );
}

#[test]
fn faltante_preserva_subtotales_y_resolucion_inmediata_350() {
    let (mut repo, ids) = fixture();
    let incompleto = patrimonio(&repo);

    assert!(incompleto.total_consolidado.is_none());
    assert!(incompleto.total_consolidado_formateado.is_none());
    assert_eq!(incompleto.cuentas.len(), 3);
    assert_eq!(incompleto.subtotales.len(), 3);

    let aviso = incompleto.tasa_faltante_aviso.unwrap();
    assert!(aviso.contains("USDT a USD"));
    assert!(aviso.contains("26/10/2026"));

    tasa(&mut repo, &ids, "USDT", "USD", "1");

    let completo = patrimonio(&repo);
    assert_eq!(completo.total_consolidado, Some(d("350.00")));
    assert!(completo.tasa_faltante_aviso.is_none());
}

#[test]
fn eliminar_anula_sin_borrar_y_vuelve_incompleto() {
    let (mut repo, ids) = fixture();
    let t = tasa(&mut repo, &ids, "USDT", "USD", "1");
    let antes = repo.eventos.len();

    EliminarTasaUseCase::nuevo(&mut repo, &Hora, &ids, "test")
        .ejecutar(EliminarTasaDto {
            tasa_id: t.id.clone(),
        })
        .unwrap();

    assert_eq!(repo.eventos.len(), antes + 1);

    assert!(repo.eventos.iter().any(|evento| {
        matches!(
            evento,
            EventoLibro::TasaRegistrada(tasa)
                if tasa.id.to_string() == t.id
        )
    }));

    assert!(patrimonio(&repo).total_consolidado.is_none());

    let historial = ListarTasasUseCase::nuevo(&repo)
        .ejecutar(Some("USDT/USD"))
        .unwrap();

    assert!(historial
        .iter()
        .any(|registro| registro.tasa.id == t.id && registro.eliminada));
}

#[test]
fn moneda_propia_cop_cuenta_y_conversion() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();

    GestionarMonedasUseCase::nuevo(&mut repo, &Hora, &ids, "test")
        .crear(CrearMonedaDto {
            codigo: "COP".into(),
            nombre: "Peso colombiano".into(),
            simbolo: "COP$".into(),
            decimales: 0,
        })
        .unwrap();

    cuenta(&mut repo, &ids, "COP", "4000");
    tasa(&mut repo, &ids, "USD", "COP", "4000");

    let p = patrimonio(&repo);

    assert_eq!(p.total_consolidado, Some(d("1.00")));
    assert_eq!(p.cuentas[0].moneda, "COP");
}

#[test]
fn rechaza_tasas_invalidas_sin_guardar() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();

    for (origen, destino, valor, dia, fuente, campo) in [
        ("USD", "VES", "0", fecha(), "Manual", "valor"),
        ("USD", "VES", "-1", fecha(), "Manual", "valor"),
        (
            "USD",
            "VES",
            "1",
            fecha().succ_opt().unwrap(),
            "Manual",
            "fecha",
        ),
        ("USD", "VES", "1", fecha(), "   ", "fuente"),
        ("XXX", "VES", "1", fecha(), "Manual", "moneda"),
        ("USD", "USD", "1", fecha(), "Manual", "moneda_destino"),
    ] {
        let error = RegistrarTasaUseCase::nuevo(&mut repo, &Hora, &ids, "test")
            .ejecutar(RegistrarTasaDto {
                moneda_origen: origen.into(),
                moneda_destino: destino.into(),
                valor: d(valor),
                fecha: dia,
                fuente: fuente.into(),
            })
            .unwrap_err();

        assert_eq!(error.campo(), campo);
    }

    assert!(repo.eventos.is_empty());
}

#[test]
fn rechaza_codigos_decimales_nombres_y_simbolos() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();

    for (codigo, nombre, simbolo, decimales) in [
        ("coP", "Peso", "$", 2),
        ("CO", "Peso", "$", 2),
        ("ABCDEF", "Peso", "$", 2),
        ("C0P", "Peso", "$", 2),
        ("COP", "Peso", "$", 9),
        ("COP", " ", "$", 2),
        ("COP", "Peso", " ", 2),
    ] {
        assert!(
            GestionarMonedasUseCase::nuevo(&mut repo, &Hora, &ids, "test")
                .crear(CrearMonedaDto {
                    codigo: codigo.into(),
                    nombre: nombre.into(),
                    simbolo: simbolo.into(),
                    decimales,
                })
                .is_err()
        );
    }

    assert!(repo.eventos.is_empty());
}

#[test]
fn codigos_unicos_frente_a_fabrica_y_personalizadas() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();

    let dto = |codigo: &str| CrearMonedaDto {
        codigo: codigo.into(),
        nombre: "Moneda".into(),
        simbolo: "M".into(),
        decimales: 2,
    };

    let mut uc = GestionarMonedasUseCase::nuevo(&mut repo, &Hora, &ids, "test");

    assert!(uc.crear(dto("USD")).is_err());
    uc.crear(dto("COP")).unwrap();
    assert!(uc.crear(dto("COP")).is_err());
    assert_eq!(uc.listar().unwrap().len(), 5);
}

#[test]
fn base_desconocida_no_cambia_default() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();

    assert_eq!(repo.obtener_moneda_base().unwrap(), "USD");

    assert!(
        GestionarMonedaBaseUseCase::nuevo(&mut repo, &Hora, &ids, "test")
            .cambiar(CambiarMonedaBaseDto {
                nueva_moneda_base: "XXX".into(),
            })
            .is_err()
    );

    assert!(repo.eventos.is_empty());

    base(&mut repo, &ids, "VES");
    assert_eq!(repo.obtener_moneda_base().unwrap(), "VES");
}

#[test]
fn eliminacion_inexistente_y_repetida_no_agrega_eventos() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();

    for id in ["mal-id".into(), Uuid::from_u128(999).to_string()] {
        assert!(EliminarTasaUseCase::nuevo(&mut repo, &Hora, &ids, "test")
            .ejecutar(EliminarTasaDto { tasa_id: id })
            .is_err());
    }

    let t = tasa(&mut repo, &ids, "USD", "VES", "887");

    EliminarTasaUseCase::nuevo(&mut repo, &Hora, &ids, "test")
        .ejecutar(EliminarTasaDto {
            tasa_id: t.id.clone(),
        })
        .unwrap();

    assert!(EliminarTasaUseCase::nuevo(&mut repo, &Hora, &ids, "test")
        .ejecutar(EliminarTasaDto { tasa_id: t.id })
        .is_err());

    assert_eq!(repo.eventos.len(), 2);
}

#[test]
fn tasa_inversa_y_sin_triangulacion() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();

    tasa(&mut repo, &ids, "USD", "VES", "887");
    tasa(&mut repo, &ids, "USDT", "VES", "1000");

    cuenta(&mut repo, &ids, "VES", "88700");
    assert_eq!(patrimonio(&repo).total_consolidado, Some(d("100.00")));

    cuenta(&mut repo, &ids, "USDT", "50");
    assert!(patrimonio(&repo).total_consolidado.is_none());
}

#[test]
fn ultima_tasa_y_fallback_al_eliminar() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();

    cuenta(&mut repo, &ids, "VES", "1000");
    tasa(&mut repo, &ids, "USD", "VES", "100");
    let nueva = tasa(&mut repo, &ids, "USD", "VES", "200");

    assert_eq!(patrimonio(&repo).total_consolidado, Some(d("5.00")));

    EliminarTasaUseCase::nuevo(&mut repo, &Hora, &ids, "test")
        .ejecutar(EliminarTasaDto { tasa_id: nueva.id })
        .unwrap();

    assert_eq!(patrimonio(&repo).total_consolidado, Some(d("10.00")));
}

#[test]
fn redondea_solo_una_vez_al_final() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();

    cuenta(&mut repo, &ids, "VES", "0.01");
    cuenta(&mut repo, &ids, "EUR", "0.01");

    tasa(&mut repo, &ids, "VES", "USD", "0.5");
    tasa(&mut repo, &ids, "EUR", "USD", "0.5");

    assert_eq!(patrimonio(&repo).total_consolidado, Some(d("0.01")));
}

#[test]
fn consulta_historica_excluye_movimientos_y_cuentas_posteriores() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();
    let c = cuenta(&mut repo, &ids, "USD", "100");

    struct HoraManana;
    impl Reloj for HoraManana {
        fn ahora(&self) -> DateTime<Utc> {
            "2026-10-27T12:00:00Z".parse().unwrap()
        }
    }

    RegistrarMovimientoUseCase::nuevo(&mut repo, &HoraManana, &ids, "test")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: c.id,
            tipo_movimiento: "Ingreso".into(),
            monto: d("20"),
            moneda: "USD".into(),
            categoria_id: "cat-salario".into(),
            descripcion: String::new(),
            fecha: fecha().succ_opt().unwrap(),
        })
        .unwrap();

    assert_eq!(patrimonio(&repo).total_consolidado, Some(d("100.00")));

    let manana = ConsultarPatrimonioUseCase::nuevo(&repo)
        .ejecutar(Some(fecha().succ_opt().unwrap()))
        .unwrap();

    assert_eq!(manana.total_consolidado, Some(d("120.00")));

    let ayer = ConsultarPatrimonioUseCase::nuevo(&repo)
        .ejecutar(Some(fecha().pred_opt().unwrap()))
        .unwrap();

    assert!(ayer.cuentas.is_empty());
}

#[test]
fn correccion_de_fecha_reubica_importe_sin_duplicar_delta() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();
    let c = cuenta(&mut repo, &ids, "USD", "1000");

    struct HoraManana;
    impl Reloj for HoraManana {
        fn ahora(&self) -> chrono::DateTime<chrono::Utc> {
            Hora.ahora() + chrono::Duration::days(1)
        }
        fn fecha_contable(&self) -> chrono::NaiveDate {
            fecha().succ_opt().unwrap()
        }
    }

    let m = RegistrarMovimientoUseCase::nuevo(&mut repo, &Hora, &ids, "test")
        .ejecutar(RegistrarMovimientoCmd {
            cuenta_id: c.id.clone(),
            tipo_movimiento: "Gasto".into(),
            monto: d("500"),
            moneda: "USD".into(),
            categoria_id: "cat-otros".into(),
            descripcion: String::new(),
            fecha: fecha(),
        })
        .unwrap();

    CorregirMovimientoUseCase::nuevo(&mut repo, &HoraManana, &ids, "test")
        .ejecutar(CorregirMovimientoCmd {
            cuenta_id: c.id,
            movimiento_original_id: m.id,
            nuevo_monto: d("50"),
            nueva_categoria_id: None,
            nueva_descripcion: None,
            nueva_fecha: Some(fecha().succ_opt().unwrap()),
        })
        .unwrap();

    assert_eq!(patrimonio(&repo).total_consolidado, Some(d("1000.00")));

    let manana = ConsultarPatrimonioUseCase::nuevo(&repo)
        .ejecutar(Some(fecha().succ_opt().unwrap()))
        .unwrap();

    assert_eq!(manana.total_consolidado, Some(d("950.00")));
}

#[test]
fn reloj_inyectado_y_lista_vacia() {
    let repo = RepositorioEnMemoria::nuevo();
    let p = patrimonio(&repo);

    assert_eq!(p.fecha_consulta, fecha());
    assert_eq!(p.total_consolidado, Some(d("0")));

    assert!(ConsultarPatrimonioUseCase::nuevo(&repo)
        .ejecutar(None)
        .is_err());
}

#[test]
fn historial_filtra_par_y_conserva_anuladas() {
    let (mut repo, ids) = fixture();
    let t = tasa(&mut repo, &ids, "EUR", "USD", "1.1");

    EliminarTasaUseCase::nuevo(&mut repo, &Hora, &ids, "test")
        .ejecutar(EliminarTasaDto { tasa_id: t.id })
        .unwrap();

    let tasas = ListarTasasUseCase::nuevo(&repo)
        .ejecutar(Some("EUR/USD"))
        .unwrap();

    assert_eq!(tasas.len(), 1);
    assert!(tasas[0].eliminada);

    assert!(ListarTasasUseCase::nuevo(&repo)
        .ejecutar(Some("malformado"))
        .is_err());
}

#[test]
fn idempotencia_en_memoria_y_en_proyeccion_de_tasas() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();

    tasa(&mut repo, &ids, "USD", "VES", "887");

    let evento = repo.eventos[0].clone();
    repo.guardar_evento(&evento).unwrap();

    assert_eq!(repo.eventos.len(), 1);

    repo.eventos.push(evento);
    assert_eq!(repo.listar_tasas_activas().unwrap().len(), 1);
}

#[test]
fn errores_de_persistencia_y_lectura_se_propagan() {
    struct Falla {
        guardar: bool,
    }

    impl RepositorioLibro for Falla {
        fn guardar_evento(&mut self, _: &EventoLibro) -> Result<(), ErrorAplicacion> {
            Err(ErrorAplicacion::Repositorio("disco".into()))
        }

        fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion> {
            if self.guardar {
                Ok(vec![])
            } else {
                Err(ErrorAplicacion::Repositorio("lectura".into()))
            }
        }

        fn existe_cuenta_con_nombre(&self, _: &str) -> Result<bool, ErrorAplicacion> {
            Ok(false)
        }
    }

    let ids = Ids::default();

    let error = RegistrarTasaUseCase::nuevo(&mut Falla { guardar: true }, &Hora, &ids, "test")
        .ejecutar(RegistrarTasaDto {
            moneda_origen: "USD".into(),
            moneda_destino: "VES".into(),
            valor: d("1"),
            fecha: fecha(),
            fuente: "manual".into(),
        })
        .unwrap_err();

    assert_eq!(error.campo(), "sistema");
    assert!(!error.a_dto().mensaje.contains("disco"));

    assert!(ConsultarPatrimonioUseCase::nuevo(&Falla { guardar: false })
        .ejecutar(Some(fecha()))
        .is_err());
}

#[test]
fn precision_moneda_base_propia_y_conversion_fuera_de_rango() {
    let mut repo = RepositorioEnMemoria::nuevo();
    let ids = Ids::default();

    GestionarMonedasUseCase::nuevo(&mut repo, &Hora, &ids, "test")
        .crear(CrearMonedaDto {
            codigo: "TOKEN".into(),
            nombre: "Token".into(),
            simbolo: "T".into(),
            decimales: 8,
        })
        .unwrap();

    cuenta(&mut repo, &ids, "USD", "0.12");
    tasa(&mut repo, &ids, "USD", "TOKEN", "1.0288065");
    base(&mut repo, &ids, "TOKEN");

    assert_eq!(patrimonio(&repo).total_consolidado, Some(d("0.12345678")));

    cuenta(&mut repo, &ids, "EUR", "2");

    RegistrarTasaUseCase::nuevo(&mut repo, &Hora, &ids, "test")
        .ejecutar(RegistrarTasaDto {
            moneda_origen: "EUR".into(),
            moneda_destino: "TOKEN".into(),
            valor: Decimal::MAX,
            fecha: fecha(),
            fuente: "Manual".into(),
        })
        .unwrap();

    assert!(ConsultarPatrimonioUseCase::nuevo(&repo)
        .ejecutar(Some(fecha()))
        .is_err());
}
