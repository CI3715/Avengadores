use std::time::Instant;

use aplicacion::{IndiceSugerencias, OrigenSugerencia};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use dominio::{
    CategoriaArchivada, CategoriaCreada, CategoriaRenombrada, CodigoMoneda, EventoLibro,
    GastoDeGrupoAplicado, Monto, MovimientoCorregido, MovimientoRegistrado, TipoCategoria,
    TipoMovimiento,
};
use rust_decimal::Decimal;
use uuid::Uuid;

fn ts(seg: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(1_764_000_000 + seg, 0).unwrap()
}

fn fecha(dia: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, dia).unwrap()
}

fn monto_ves(enteros: i64) -> Monto {
    Monto::nuevo(
        Decimal::new(enteros * 100, 2),
        CodigoMoneda::de_str("VES").unwrap(),
    )
    .unwrap()
}

fn uuid_n(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

struct EscenarioEnunciado {
    eventos: Vec<EventoLibro>,
    sub_mercado: Uuid,
    sub_restaurantes: Uuid,
    sub_delivery: Uuid,
    sub_gasolina: Uuid,
}

/// Construye exactamente el historial del enunciado (Sección 2.4 / Página 4):
/// - Subcategorías: Alimentación > Mercado, Restaurantes, Delivery; Transporte > Gasolina.
/// - Movimientos manuales:
///   1. "Mercado del sábado" -> Alimentación > Mercado
///   2. "Gasolina bomba Las Mercedes" -> Transporte > Gasolina
///   3. "Pizza con amigos" -> Alimentación > Restaurantes
fn construir_escenario_enunciado() -> EscenarioEnunciado {
    let cuenta_id = uuid_n(1);
    let sub_mercado = uuid_n(10);
    let sub_restaurantes = uuid_n(11);
    let sub_delivery = uuid_n(12);
    let sub_gasolina = uuid_n(13);

    let eventos = vec![
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: sub_mercado,
            nombre: "Mercado".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(1),
            dispositivo_origen: "laptop".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: sub_restaurantes,
            nombre: "Restaurantes".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(2),
            dispositivo_origen: "laptop".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: sub_delivery,
            nombre: "Delivery".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(3),
            dispositivo_origen: "laptop".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: sub_gasolina,
            nombre: "Gasolina".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-trans".to_string()),
            timestamp: ts(4),
            dispositivo_origen: "laptop".to_string(),
        }),
        EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
            id: uuid_n(100),
            cuenta_id,
            tipo: TipoMovimiento::Gasto,
            monto: monto_ves(20_000),
            categoria_id: sub_mercado.to_string(),
            descripcion: "Mercado del sábado".to_string(),
            fecha: fecha(3),
            timestamp: ts(10),
            dispositivo_origen: "laptop".to_string(),
        }),
        EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
            id: uuid_n(101),
            cuenta_id,
            tipo: TipoMovimiento::Gasto,
            monto: monto_ves(15_000),
            categoria_id: sub_gasolina.to_string(),
            descripcion: "Gasolina bomba Las Mercedes".to_string(),
            fecha: fecha(5),
            timestamp: ts(20),
            dispositivo_origen: "laptop".to_string(),
        }),
        EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
            id: uuid_n(102),
            cuenta_id,
            tipo: TipoMovimiento::Gasto,
            monto: monto_ves(26_610),
            categoria_id: sub_restaurantes.to_string(),
            descripcion: "Pizza con amigos".to_string(),
            fecha: fecha(10),
            timestamp: ts(30),
            dispositivo_origen: "laptop".to_string(),
        }),
    ];

    EscenarioEnunciado {
        eventos,
        sub_mercado,
        sub_restaurantes,
        sub_delivery,
        sub_gasolina,
    }
}

#[test]
fn tabla_de_casos_del_enunciado_entrega_9() {
    let esc = construir_escenario_enunciado();
    let indice = IndiceSugerencias::construir(&esc.eventos);

    // Caso 1: "MERCADO DEL SÁBADO" -> Alimentación > Mercado (Coincidencia exacta tras normalizar)
    let c1 = indice
        .sugerir("MERCADO DEL SÁBADO!")
        .expect("debe sugerir coincidencia exacta");
    assert_eq!(c1.categoria_id, "cat-alim");
    assert_eq!(c1.categoria_nombre, "Alimentación");
    assert_eq!(
        c1.subcategoria_id.as_deref(),
        Some(esc.sub_mercado.to_string().as_str())
    );
    assert_eq!(c1.subcategoria_nombre.as_deref(), Some("Mercado"));
    assert_eq!(c1.etiqueta_completa, "Alimentación > Mercado");
    assert_eq!(c1.origen, OrigenSugerencia::HistorialExacto);
    assert!(c1.motivo.contains("Coincidencia exacta tras normalizar"));
    assert!(c1.motivo.contains("Mercado del sábado"));

    // Caso 2: "mercado" -> Alimentación > Mercado (Palabra en común con el historial)
    let c2 = indice
        .sugerir("mercado")
        .expect("debe sugerir por palabra en común");
    assert_eq!(c2.etiqueta_completa, "Alimentación > Mercado");
    assert_eq!(c2.origen, OrigenSugerencia::PalabrasEnComun);
    assert!(c2.motivo.contains("Palabra en común con el historial"));

    // Caso 3a: "gasolina" con historial -> Transporte > Gasolina (Palabra en común con el historial)
    let c3 = indice
        .sugerir("gasolina")
        .expect("debe sugerir Transporte > Gasolina");
    assert_eq!(c3.categoria_id, "cat-trans");
    assert_eq!(
        c3.subcategoria_id.as_deref(),
        Some(esc.sub_gasolina.to_string().as_str())
    );
    assert_eq!(c3.etiqueta_completa, "Transporte > Gasolina");
    assert_eq!(c3.origen, OrigenSugerencia::PalabrasEnComun);

    // Caso 3b: "gasolina" sin historial previo pero con subcategoría activa -> Diccionario de fábrica
    let solo_cats: Vec<EventoLibro> = esc
        .eventos
        .iter()
        .filter(|e| matches!(e, EventoLibro::CategoriaCreada(_)))
        .cloned()
        .collect();
    let indice_sin_hist = IndiceSugerencias::construir(&solo_cats);
    let c3_dic = indice_sin_hist
        .sugerir("gasolina")
        .expect("diccionario debe resolver subcategoría Gasolina activa");
    assert_eq!(c3_dic.etiqueta_completa, "Transporte > Gasolina");
    assert_eq!(c3_dic.origen, OrigenSugerencia::DiccionarioFabrica);

    // Caso 3c: "gasolina" en libro vacío (sin subcategoría Gasolina creada) -> cae a Transporte base
    let indice_vacio = IndiceSugerencias::construir(&[]);
    let c3_base = indice_vacio
        .sugerir("gasolina")
        .expect("diccionario debe caer a Transporte cuando no existe subcategoría");
    assert_eq!(c3_base.categoria_id, "cat-trans");
    assert_eq!(c3_base.subcategoria_id, None);
    assert_eq!(c3_base.etiqueta_completa, "Transporte");
    assert_eq!(c3_base.origen, OrigenSugerencia::DiccionarioFabrica);

    // Caso 4: "farmacia" -> Salud (Diccionario de fábrica)
    let c4 = indice
        .sugerir("farmacia")
        .expect("debe sugerir Salud por diccionario");
    assert_eq!(c4.categoria_id, "cat-salud");
    assert_eq!(c4.subcategoria_id, None);
    assert_eq!(c4.etiqueta_completa, "Salud");
    assert_eq!(c4.origen, OrigenSugerencia::DiccionarioFabrica);
    assert!(c4.motivo.contains("Diccionario de fábrica"));

    // Caso 5: "regalo para ana" -> Sin sugerencia (None, jamás adivina 'Otros')
    assert_eq!(indice.sugerir("regalo para ana"), None);
    assert_eq!(indice.sugerir("   "), None);
    assert_eq!(indice.sugerir("¡!"), None);
}

#[test]
fn eleccion_y_correccion_del_usuario_ganan_al_diccionario_de_fabrica() {
    let mut esc = construir_escenario_enunciado();

    // Inicialmente "farmacia" sugiere Salud por diccionario
    let inicial = IndiceSugerencias::construir(&esc.eventos)
        .sugerir("farmacia")
        .unwrap();
    assert_eq!(inicial.categoria_id, "cat-salud");
    assert_eq!(inicial.origen, OrigenSugerencia::DiccionarioFabrica);

    // El usuario cambia la sugerencia antes de confirmar y registra "Farmacia" en Alimentación > Mercado
    let mov_farmacia_id = uuid_n(200);
    esc.eventos
        .push(EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
            id: mov_farmacia_id,
            cuenta_id: uuid_n(1),
            tipo: TipoMovimiento::Gasto,
            monto: monto_ves(1_500),
            categoria_id: esc.sub_mercado.to_string(),
            descripcion: "Farmacia".to_string(),
            fecha: fecha(12),
            timestamp: ts(40),
            dispositivo_origen: "laptop".to_string(),
        }));

    let tras_confirmar = IndiceSugerencias::construir(&esc.eventos)
        .sugerir("farmacia")
        .unwrap();
    assert_eq!(tras_confirmar.etiqueta_completa, "Alimentación > Mercado");
    assert_eq!(tras_confirmar.origen, OrigenSugerencia::HistorialExacto);

    // Si además corrige posteriormente la categoría con MovimientoCorregido -> gana la corrección
    esc.eventos
        .push(EventoLibro::MovimientoCorregido(MovimientoCorregido {
            id: uuid_n(201),
            cuenta_id: uuid_n(1),
            movimiento_original_id: mov_farmacia_id,
            monto_ajuste: monto_ves(0),
            nuevo_monto_vigente: monto_ves(1_500),
            nueva_categoria_id: Some(esc.sub_restaurantes.to_string()),
            nueva_descripcion: None,
            nueva_fecha: None,
            timestamp: ts(50),
            dispositivo_origen: "laptop".to_string(),
        }));

    let tras_corregir = IndiceSugerencias::construir(&esc.eventos)
        .sugerir("farmacia")
        .unwrap();
    assert_eq!(
        tras_corregir.etiqueta_completa,
        "Alimentación > Restaurantes"
    );
    assert_eq!(tras_corregir.origen, OrigenSugerencia::CorreccionUsuario);
}

#[test]
fn nunca_sugiere_categorias_archivadas_y_refleja_renombres() {
    let mut esc = construir_escenario_enunciado();

    // Registrar un gasto en Delivery
    esc.eventos
        .push(EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
            id: uuid_n(300),
            cuenta_id: uuid_n(1),
            tipo: TipoMovimiento::Gasto,
            monto: monto_ves(5_000),
            categoria_id: esc.sub_delivery.to_string(),
            descripcion: "Delivery de sushi".to_string(),
            fecha: fecha(15),
            timestamp: ts(60),
            dispositivo_origen: "laptop".to_string(),
        }));

    assert_eq!(
        IndiceSugerencias::construir(&esc.eventos)
            .sugerir("delivery de sushi")
            .unwrap()
            .etiqueta_completa,
        "Alimentación > Delivery"
    );

    // Archivar Delivery: ya no debe aparecer en sugerencias exactas ni por palabras;
    // y el diccionario cae a la categoría padre activa ("Alimentación") solo si aplica palabra clave
    esc.eventos
        .push(EventoLibro::CategoriaArchivada(CategoriaArchivada {
            id: uuid_n(301),
            categoria_id: esc.sub_delivery.to_string(),
            timestamp: ts(70),
            dispositivo_origen: "laptop".to_string(),
        }));

    let indice_post_archivo = IndiceSugerencias::construir(&esc.eventos);
    assert_eq!(indice_post_archivo.sugerir("sushi"), None);
    let sug_delivery = indice_post_archivo.sugerir("delivery de sushi").unwrap();
    assert_ne!(
        sug_delivery.subcategoria_id.as_deref(),
        Some(esc.sub_delivery.to_string().as_str()),
        "jamás debe sugerir la subcategoría archivada Delivery"
    );
    assert_eq!(sug_delivery.etiqueta_completa, "Alimentación");

    // Renombrar Mercado -> Supermercado actualiza la etiqueta sugerida sin tocar movimientos previos
    esc.eventos
        .push(EventoLibro::CategoriaRenombrada(CategoriaRenombrada {
            id: uuid_n(302),
            categoria_id: esc.sub_mercado.to_string(),
            nuevo_nombre: "Supermercado".to_string(),
            timestamp: ts(80),
            dispositivo_origen: "laptop".to_string(),
        }));

    let indice_renombrado = IndiceSugerencias::construir(&esc.eventos);
    let sug_mercado = indice_renombrado.sugerir("MERCADO DEL SÁBADO").unwrap();
    assert_eq!(sug_mercado.etiqueta_completa, "Alimentación > Supermercado");
}

#[test]
fn desempate_determinista_e_independencia_de_orden_y_cuotas_de_grupo() {
    let mut esc = construir_escenario_enunciado();

    // Un gasto de grupo o un ingreso con texto "regalo para ana" NO debe alimentar sugerencias manuales
    esc.eventos
        .push(EventoLibro::GastoDeGrupoAplicado(GastoDeGrupoAplicado {
            id: uuid_n(400),
            evento_servidor_id: "srv-1".to_string(),
            grupo_id: "grp-1".to_string(),
            gasto_id: "gst-1".to_string(),
            cuenta_id: uuid_n(1),
            monto: monto_ves(1_000),
            descripcion: "regalo para ana".to_string(),
            fecha: fecha(16),
            incluye_redondeo: false,
            categoria_id: Some("cat-entre".to_string()),
            timestamp: ts(90),
            dispositivo_origen: "servidor".to_string(),
        }));
    esc.eventos
        .push(EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
            id: uuid_n(401),
            cuenta_id: uuid_n(1),
            tipo: TipoMovimiento::Ingreso,
            monto: monto_ves(5_000),
            categoria_id: "cat-salario".to_string(),
            descripcion: "regalo para ana".to_string(),
            fecha: fecha(16),
            timestamp: ts(95),
            dispositivo_origen: "laptop".to_string(),
        }));

    let indice_a = IndiceSugerencias::construir(&esc.eventos);
    assert_eq!(indice_a.sugerir("regalo para ana"), None);

    // Invertir el orden de llegada de los eventos produce exactamente el mismo resultado
    let mut eventos_invertidos = esc.eventos.clone();
    eventos_invertidos.reverse();
    let indice_b = IndiceSugerencias::construir(&eventos_invertidos);

    for consulta in [
        "MERCADO DEL SÁBADO",
        "mercado",
        "gasolina",
        "farmacia",
        "pizza",
        "regalo para ana",
    ] {
        assert_eq!(
            indice_a.sugerir(consulta),
            indice_b.sugerir(consulta),
            "determinismo falló para consulta '{consulta}'"
        );
    }
}

#[test]
fn rendimiento_50_000_movimientos_responde_en_menos_de_200_ms() {
    let esc = construir_escenario_enunciado();
    let mut eventos = esc.eventos;
    let cuenta_id = uuid_n(1);

    let categorias_rotacion = [
        esc.sub_mercado.to_string(),
        esc.sub_restaurantes.to_string(),
        esc.sub_gasolina.to_string(),
        "cat-serv".to_string(),
        "cat-salud".to_string(),
        "cat-educ".to_string(),
        "cat-entre".to_string(),
        "cat-ropa".to_string(),
    ];

    for i in 0..50_000u32 {
        let cat = &categorias_rotacion[(i as usize) % categorias_rotacion.len()];
        eventos.push(EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
            id: Uuid::from_u128(10_000 + i as u128),
            cuenta_id,
            tipo: TipoMovimiento::Gasto,
            monto: monto_ves(100 + (i % 900) as i64),
            categoria_id: cat.clone(),
            descripcion: format!("Compra cotidiana lote {} tienda barrial {}", i % 250, i),
            fecha: fecha(1 + (i % 28)),
            timestamp: ts(1_000 + i as i64),
            dispositivo_origen: "bench-node".to_string(),
        }));
    }

    let indice = IndiceSugerencias::construir(&eventos);

    let consultas = [
        "MERCADO DEL SÁBADO",
        "mercado",
        "gasolina",
        "farmacia",
        "regalo para ana",
        "compra cotidiana lote 42",
    ];

    for consulta in consultas {
        let inicio = Instant::now();
        let _respuesta = indice.sugerir(consulta);
        let duracion = inicio.elapsed();
        assert!(
            duracion.as_millis() < 200,
            "La consulta '{consulta}' con 50.000 movimientos tardó {} ms (límite < 200 ms)",
            duracion.as_millis()
        );
    }
}
