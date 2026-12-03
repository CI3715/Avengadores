use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

use aplicacion::{
    casos_de_uso::{
        ArchivarCategoriaUseCase, CrearCategoriaUseCase, EliminarCategoriaUseCase,
        ListarCategoriasUseCase, RenombrarCategoriaUseCase,
    },
    dtos::{CategoriaDto, CrearCategoriaDto},
    errores::ErrorAplicacion,
    puertos::{GeneradorId, Reloj, RepositorioLibro},
};
use chrono::{DateTime, TimeZone, Utc};
use dominio::{EventoLibro, PresupuestoDefinido};
use rust_decimal::Decimal;
use uuid::Uuid;

#[derive(Default)]
struct Repo {
    eventos: Vec<EventoLibro>,
}

impl RepositorioLibro for Repo {
    fn guardar_evento(&mut self, evento: &EventoLibro) -> Result<(), ErrorAplicacion> {
        self.eventos.push(evento.clone());
        Ok(())
    }

    fn listar_eventos(&self) -> Result<Vec<EventoLibro>, ErrorAplicacion> {
        Ok(self.eventos.clone())
    }

    fn existe_cuenta_con_nombre(&self, _: &str) -> Result<bool, ErrorAplicacion> {
        Ok(false)
    }
}

#[derive(Default)]
struct RelojPrueba(AtomicI64);

impl Reloj for RelojPrueba {
    fn ahora(&self) -> DateTime<Utc> {
        let segundo = 1_790_000_000 + self.0.fetch_add(1, Ordering::SeqCst);
        Utc.timestamp_opt(segundo, 0).unwrap()
    }
}

#[derive(Default)]
struct Ids(AtomicU64);

impl GeneradorId for Ids {
    fn nuevo_id(&self) -> Uuid {
        Uuid::from_u128(u128::from(self.0.fetch_add(1, Ordering::SeqCst) + 1))
    }
}

fn crear(
    repo: &mut Repo,
    reloj: &RelojPrueba,
    ids: &Ids,
    nombre: &str,
    tipo: &str,
    padre: Option<&str>,
) -> Result<CategoriaDto, ErrorAplicacion> {
    CrearCategoriaUseCase::nuevo(repo, reloj, ids, "prueba").ejecutar_dto(CrearCategoriaDto {
        nombre: nombre.into(),
        tipo: tipo.into(),
        padre_id: padre.map(str::to_string),
    })
}

#[test]
fn subcategoria_hereda_tipo_y_rechaza_tercer_nivel() {
    let (mut repo, reloj, ids) = (Repo::default(), RelojPrueba::default(), Ids::default());
    let hija = crear(
        &mut repo,
        &reloj,
        &ids,
        "Bonificaciones",
        "",
        Some("cat-salario"),
    )
    .unwrap();
    assert_eq!(hija.tipo, "ingreso");
    assert_eq!(hija.padre_id.as_deref(), Some("cat-salario"));

    assert!(crear(&mut repo, &reloj, &ids, "Nivel tres", "", Some(&hija.id)).is_err());
    assert!(crear(
        &mut repo,
        &reloj,
        &ids,
        "Tipo incorrecto",
        "gasto",
        Some("cat-salario")
    )
    .is_err());
    assert!(crear(
        &mut repo,
        &reloj,
        &ids,
        "Sin padre",
        "",
        Some("inexistente")
    )
    .is_err());
}

#[test]
fn nombres_duplicados_se_comprueban_entre_hermanas() {
    let (mut repo, reloj, ids) = (Repo::default(), RelojPrueba::default(), Ids::default());
    crear(&mut repo, &reloj, &ids, "Café", "", Some("cat-alim")).unwrap();

    assert!(crear(&mut repo, &reloj, &ids, "  CAFE  ", "", Some("cat-alim")).is_err());
    assert!(crear(&mut repo, &reloj, &ids, "Café", "", Some("cat-otros")).is_ok());
    assert!(crear(&mut repo, &reloj, &ids, "ALIMENTACION", "gasto", None).is_err());
    assert!(crear(&mut repo, &reloj, &ids, "!!!", "gasto", None).is_err());
}

#[test]
fn renombrar_actualiza_el_listado_y_protege_bases_y_hermanas() {
    let (mut repo, reloj, ids) = (Repo::default(), RelojPrueba::default(), Ids::default());
    let primera = crear(&mut repo, &reloj, &ids, "Primera", "", Some("cat-alim")).unwrap();
    let segunda = crear(&mut repo, &reloj, &ids, "Segunda", "", Some("cat-alim")).unwrap();

    let mut caso = RenombrarCategoriaUseCase::nuevo(&mut repo, &reloj, &ids, "prueba");
    assert!(caso.ejecutar("cat-alim", "Cambio prohibido").is_err());
    assert!(caso.ejecutar(&primera.id, &segunda.nombre).is_err());
    let renombrada = caso.ejecutar(&primera.id, "Desayunos").unwrap();
    assert_eq!(renombrada.nombre, "Desayunos");

    let listado = ListarCategoriasUseCase::nuevo(&repo).ejecutar().unwrap();
    assert_eq!(
        listado
            .iter()
            .find(|categoria| categoria.id == primera.id)
            .unwrap()
            .nombre,
        "Desayunos",
    );
}

#[test]
fn archivar_padre_oculta_hijas_y_conserva_historial() {
    let (mut repo, reloj, ids) = (Repo::default(), RelojPrueba::default(), Ids::default());
    let padre = crear(&mut repo, &reloj, &ids, "Viaje", "gasto", None).unwrap();
    let hija = crear(&mut repo, &reloj, &ids, "Hotel", "", Some(&padre.id)).unwrap();

    ArchivarCategoriaUseCase::nuevo(&mut repo, &reloj, &ids, "prueba")
        .ejecutar(&padre.id)
        .unwrap();

    let listado = ListarCategoriasUseCase::nuevo(&repo);
    assert!(!listado
        .ejecutar()
        .unwrap()
        .iter()
        .any(|categoria| { categoria.id == padre.id || categoria.id == hija.id }));

    let historial = listado.ejecutar_con_archivadas(true).unwrap();
    for id in [&padre.id, &hija.id] {
        assert!(
            historial
                .iter()
                .find(|categoria| &categoria.id == id)
                .unwrap()
                .archivada
        );
    }

    let cantidad = repo.eventos.len();
    ArchivarCategoriaUseCase::nuevo(&mut repo, &reloj, &ids, "prueba")
        .ejecutar(&padre.id)
        .unwrap();
    assert_eq!(repo.eventos.len(), cantidad);
    assert!(crear(&mut repo, &reloj, &ids, "Otra", "", Some(&padre.id)).is_err());
}

#[test]
fn eliminar_rechaza_bases_presupuestos_y_padres_con_hijas() {
    let (mut repo, reloj, ids) = (Repo::default(), RelojPrueba::default(), Ids::default());
    let padre = crear(&mut repo, &reloj, &ids, "Viajes", "gasto", None).unwrap();
    crear(&mut repo, &reloj, &ids, "Hotel", "", Some(&padre.id)).unwrap();

    let usada = crear(&mut repo, &reloj, &ids, "Con presupuesto", "gasto", None).unwrap();
    repo.guardar_evento(&EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
        id: ids.nuevo_id(),
        categoria_id: usada.id.clone(),
        monto_limite: Decimal::from(100),
        moneda: "USD".into(),
        umbral_porcentaje: 80,
        anio_mes: "2026-12".into(),
        timestamp: reloj.ahora(),
        dispositivo_origen: "prueba".into(),
    }))
    .unwrap();

    let mut caso = EliminarCategoriaUseCase::nuevo(&mut repo, &reloj, &ids, "prueba");
    assert!(caso.ejecutar("cat-alim").is_err());
    assert!(caso.ejecutar(&padre.id).is_err());

    let error = caso.ejecutar(&usada.id).unwrap_err();
    assert!(error.to_string().contains("archivarla"));
}

#[test]
fn eliminar_categoria_sin_uso_emite_evento_y_la_quita_del_catalogo() {
    let (mut repo, reloj, ids) = (Repo::default(), RelojPrueba::default(), Ids::default());
    let categoria = crear(&mut repo, &reloj, &ids, "Temporal", "gasto", None).unwrap();

    EliminarCategoriaUseCase::nuevo(&mut repo, &reloj, &ids, "prueba")
        .ejecutar(&categoria.id)
        .unwrap();

    assert!(matches!(
        repo.eventos.last(),
        Some(EventoLibro::CategoriaEliminada(_))
    ));
    assert!(!ListarCategoriasUseCase::nuevo(&repo)
        .ejecutar_con_archivadas(true)
        .unwrap()
        .iter()
        .any(|item| item.id == categoria.id));
    assert!(matches!(
        repo.eventos.first(),
        Some(EventoLibro::CategoriaCreada(_))
    ));
}

#[test]
fn eliminar_categoria_con_movimientos_ofrece_archivarla() {
    let (mut repo, reloj, ids) = (Repo::default(), RelojPrueba::default(), Ids::default());
    let categoria = crear(&mut repo, &reloj, &ids, "Compras", "gasto", None).unwrap();

    repo.guardar_evento(&EventoLibro::MovimientoRegistrado(
        dominio::MovimientoRegistrado {
            id: ids.nuevo_id(),
            cuenta_id: Uuid::new_v4(),
            tipo: dominio::TipoMovimiento::Gasto,
            monto: dominio::Monto::nuevo(Decimal::from(25), dominio::CodigoMoneda::USD).unwrap(),
            categoria_id: categoria.id.clone(),
            descripcion: "Compra de prueba".into(),
            fecha: reloj.ahora().date_naive(),
            timestamp: reloj.ahora(),
            dispositivo_origen: "prueba".into(),
        },
    ))
    .unwrap();

    let eventos_antes = repo.eventos.len();
    let error = EliminarCategoriaUseCase::nuevo(&mut repo, &reloj, &ids, "prueba")
        .ejecutar(&categoria.id)
        .unwrap_err();

    assert!(matches!(
        error,
        ErrorAplicacion::Dominio(dominio::ErrorDominio::CategoriaConMovimientosOPresupuesto)
    ));
    assert!(error.to_string().contains("archivarla"));
    assert_eq!(repo.eventos.len(), eventos_antes);
}
