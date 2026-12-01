use aplicacion::{
    proyectar_categorias, proyectar_presupuesto_vigente, proyectar_presupuestos_mes,
    PresupuestoVigente,
};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use dominio::{
    CategoriaArchivada, CategoriaCreada, CategoriaEliminada, CategoriaRenombrada, CodigoMoneda,
    EventoLibro, GastoDeGrupoAplicado, Monto, MovimientoCorregido, MovimientoRegistrado,
    PresupuestoDefinido, PresupuestoQuitado, TipoCategoria, TipoMovimiento,
};
use rust_decimal::Decimal;
use uuid::Uuid;

fn dec_usd(enteros: i64) -> Decimal {
    Decimal::new(enteros * 100, 2)
}

fn usd() -> CodigoMoneda {
    CodigoMoneda::de_str("USD").unwrap()
}

fn ts(seg: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(1_760_000_000 + seg, 0).unwrap()
}

fn uuid_n(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

#[test]
fn proyeccion_base_incluye_once_categorias_sin_duplicados() {
    let proyectadas = proyectar_categorias(&[]);
    assert_eq!(proyectadas.len(), 11);
    assert!(proyectadas
        .iter()
        .all(|c| !c.es_personalizada && !c.archivada && !c.tiene_nombre_duplicado));
}

#[test]
fn archivar_padre_archiva_en_cascada_a_sus_subcategorias() {
    let padre_id = uuid_n(100);
    let hijo1_id = uuid_n(101);
    let hijo2_id = uuid_n(102);
    let otra_id = uuid_n(103);

    let eventos = vec![
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: padre_id,
            nombre: "Mascotas".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: None,
            timestamp: ts(1),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: hijo1_id,
            nombre: "Veterinario".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some(padre_id.to_string()),
            timestamp: ts(2),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: hijo2_id,
            nombre: "Alimento".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some(padre_id.to_string()),
            timestamp: ts(3),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: otra_id,
            nombre: "Viajes".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: None,
            timestamp: ts(4),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::CategoriaArchivada(CategoriaArchivada {
            id: uuid_n(104),
            categoria_id: padre_id.to_string(),
            timestamp: ts(5),
            dispositivo_origen: "dev-a".to_string(),
        }),
    ];

    let proyectadas = proyectar_categorias(&eventos);
    let find = |id: Uuid| {
        proyectadas
            .iter()
            .find(|c| c.id == id.to_string())
            .expect("categoría debe existir")
    };

    assert!(find(padre_id).archivada);
    assert!(find(hijo1_id).archivada);
    assert!(find(hijo2_id).archivada);
    assert!(!find(otra_id).archivada);
}

#[test]
fn detecta_hermanas_duplicadas_tras_sync_y_limpia_flag_al_archivar_una() {
    let sub_a = uuid_n(201);
    let sub_b = uuid_n(202);
    let sub_otro_padre = uuid_n(203);

    let base_eventos = vec![
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: sub_a,
            nombre: "Café y Postres!".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(1),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: sub_b,
            nombre: "cafe y postres".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(2),
            dispositivo_origen: "dev-b".to_string(),
        }),
        // Mismo nombre normalizado, pero bajo otro padre: no es duplicada
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: sub_otro_padre,
            nombre: "Cafe y Postres".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-entre".to_string()),
            timestamp: ts(3),
            dispositivo_origen: "dev-b".to_string(),
        }),
    ];

    let proyectadas = proyectar_categorias(&base_eventos);
    let a = proyectadas
        .iter()
        .find(|c| c.id == sub_a.to_string())
        .unwrap();
    let b = proyectadas
        .iter()
        .find(|c| c.id == sub_b.to_string())
        .unwrap();
    let c = proyectadas
        .iter()
        .find(|c| c.id == sub_otro_padre.to_string())
        .unwrap();

    assert!(a.tiene_nombre_duplicado);
    assert!(b.tiene_nombre_duplicado);
    assert!(!c.tiene_nombre_duplicado);

    // Al archivar sub_b, sub_a deja de tener duplicado activo
    let mut con_archivo = base_eventos;
    con_archivo.push(EventoLibro::CategoriaArchivada(CategoriaArchivada {
        id: uuid_n(204),
        categoria_id: sub_b.to_string(),
        timestamp: ts(4),
        dispositivo_origen: "dev-a".to_string(),
    }));

    let proyectadas_2 = proyectar_categorias(&con_archivo);
    let a2 = proyectadas_2
        .iter()
        .find(|c| c.id == sub_a.to_string())
        .unwrap();
    let b2 = proyectadas_2
        .iter()
        .find(|c| c.id == sub_b.to_string())
        .unwrap();

    assert!(!a2.tiene_nombre_duplicado);
    assert!(b2.archivada);
    assert!(!b2.tiene_nombre_duplicado);
}

#[test]
fn renombre_eliminacion_y_rastreo_de_uso_en_categorias() {
    let cat_temporal = uuid_n(301);
    let cat_renombrada = uuid_n(302);
    let cat_corregida = uuid_n(303);
    let cat_presupuestada = uuid_n(304);
    let cuenta_id = uuid_n(999);

    let eventos = vec![
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: cat_temporal,
            nombre: "Temporal".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: None,
            timestamp: ts(1),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: cat_renombrada,
            nombre: "Mercdo".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(2),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: cat_corregida,
            nombre: "Delivery".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(3),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: cat_presupuestada,
            nombre: "Ropa deportiva".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-ropa".to_string()),
            timestamp: ts(4),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::CategoriaRenombrada(CategoriaRenombrada {
            id: uuid_n(305),
            categoria_id: cat_renombrada.to_string(),
            nuevo_nombre: "Mercado".to_string(),
            timestamp: ts(5),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::CategoriaEliminada(CategoriaEliminada {
            id: uuid_n(306),
            categoria_id: cat_temporal.to_string(),
            timestamp: ts(6),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
            id: uuid_n(307),
            cuenta_id,
            tipo: TipoMovimiento::Gasto,
            monto: Monto::nuevo(dec_usd(25), usd()).unwrap(),
            categoria_id: cat_renombrada.to_string(),
            descripcion: "Compra".to_string(),
            fecha: NaiveDate::from_ymd_opt(2026, 11, 3).unwrap(),
            timestamp: ts(7),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::MovimientoCorregido(MovimientoCorregido {
            id: uuid_n(308),
            cuenta_id,
            movimiento_original_id: uuid_n(307),
            monto_ajuste: Monto::nuevo(dec_usd(5), usd()).unwrap(),
            nuevo_monto_vigente: Monto::nuevo(dec_usd(30), usd()).unwrap(),
            nueva_categoria_id: Some(cat_corregida.to_string()),
            nueva_descripcion: None,
            nueva_fecha: None,
            timestamp: ts(8),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::GastoDeGrupoAplicado(GastoDeGrupoAplicado {
            id: uuid_n(309),
            evento_servidor_id: "srv-1".to_string(),
            grupo_id: "grp-1".to_string(),
            gasto_id: "g-1".to_string(),
            cuenta_id,
            monto: Monto::nuevo(dec_usd(10), usd()).unwrap(),
            descripcion: "Cena".to_string(),
            fecha: NaiveDate::from_ymd_opt(2026, 11, 4).unwrap(),
            incluye_redondeo: false,
            categoria_id: None, // debe contar para cat-otros
            timestamp: ts(9),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
            id: uuid_n(310),
            categoria_id: cat_presupuestada.to_string(),
            monto_limite: dec_usd(100),
            moneda: "USD".to_string(),
            umbral_porcentaje: 80,
            anio_mes: "2026-11".to_string(),
            timestamp: ts(10),
            dispositivo_origen: "dev-a".to_string(),
        }),
    ];

    let proyectadas = proyectar_categorias(&eventos);
    assert!(proyectadas.iter().all(|c| c.id != cat_temporal.to_string()));

    let renombrada = proyectadas
        .iter()
        .find(|c| c.id == cat_renombrada.to_string())
        .unwrap();
    assert_eq!(renombrada.nombre, "Mercado");
    assert!(renombrada.tiene_movimientos_o_presupuesto);

    let corregida = proyectadas
        .iter()
        .find(|c| c.id == cat_corregida.to_string())
        .unwrap();
    assert!(corregida.tiene_movimientos_o_presupuesto);

    let otros = proyectadas.iter().find(|c| c.id == "cat-otros").unwrap();
    assert!(otros.tiene_movimientos_o_presupuesto);

    let presupuestada = proyectadas
        .iter()
        .find(|c| c.id == cat_presupuestada.to_string())
        .unwrap();
    assert!(presupuestada.tiene_movimientos_o_presupuesto);

    let salud = proyectadas.iter().find(|c| c.id == "cat-salud").unwrap();
    assert!(!salud.tiene_movimientos_o_presupuesto);
}

#[test]
fn presupuesto_vigente_respeta_historico_cambios_y_eliminacion() {
    let eventos = vec![
        EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
            id: uuid_n(401),
            categoria_id: "cat-alim".to_string(),
            monto_limite: dec_usd(500),
            moneda: "USD".to_string(),
            umbral_porcentaje: 80,
            anio_mes: "2026-10".to_string(),
            timestamp: ts(1),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
            id: uuid_n(402),
            categoria_id: "cat-alim".to_string(),
            monto_limite: dec_usd(650),
            moneda: "USD".to_string(),
            umbral_porcentaje: 85,
            anio_mes: "2026-11".to_string(),
            timestamp: ts(2),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::PresupuestoQuitado(PresupuestoQuitado {
            id: uuid_n(403),
            categoria_id: "cat-alim".to_string(),
            anio_mes: "2026-12".to_string(),
            timestamp: ts(3),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
            id: uuid_n(404),
            categoria_id: "cat-trans".to_string(),
            monto_limite: dec_usd(120),
            moneda: "USD".to_string(),
            umbral_porcentaje: 75,
            anio_mes: "2026-11".to_string(),
            timestamp: ts(4),
            dispositivo_origen: "dev-a".to_string(),
        }),
    ];

    // Antes de definirse: None
    assert_eq!(
        proyectar_presupuesto_vigente(&eventos, "cat-alim", "2026-09"),
        None
    );

    // Mes 2026-10 mantiene límite histórico
    assert_eq!(
        proyectar_presupuesto_vigente(&eventos, "cat-alim", "2026-10"),
        Some(PresupuestoVigente {
            categoria_id: "cat-alim".to_string(),
            monto_limite: dec_usd(500),
            moneda: "USD".to_string(),
            umbral_porcentaje: 80,
            anio_mes_inicio: "2026-10".to_string(),
        })
    );

    // Mes 2026-11 aplica nuevo límite
    assert_eq!(
        proyectar_presupuesto_vigente(&eventos, "cat-alim", "2026-11"),
        Some(PresupuestoVigente {
            categoria_id: "cat-alim".to_string(),
            monto_limite: dec_usd(650),
            moneda: "USD".to_string(),
            umbral_porcentaje: 85,
            anio_mes_inicio: "2026-11".to_string(),
        })
    );

    // Mes 2026-12 y posteriores fueron quitados
    assert_eq!(
        proyectar_presupuesto_vigente(&eventos, "cat-alim", "2026-12"),
        None
    );
    assert_eq!(
        proyectar_presupuesto_vigente(&eventos, "cat-alim", "2027-01"),
        None
    );

    // Proyección de todo el mes
    let mes_nov = proyectar_presupuestos_mes(&eventos, "2026-11");
    assert_eq!(mes_nov.len(), 2);
    assert_eq!(mes_nov[0].categoria_id, "cat-alim");
    assert_eq!(mes_nov[1].categoria_id, "cat-trans");

    let mes_dic = proyectar_presupuestos_mes(&eventos, "2026-12");
    assert_eq!(mes_dic.len(), 1);
    assert_eq!(mes_dic[0].categoria_id, "cat-trans");
}

#[test]
fn proyecciones_son_deterministas_sin_importar_orden_de_entrada() {
    let cat_id = uuid_n(501);
    let mut eventos_orden_a = vec![
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: cat_id,
            nombre: "Inicial".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(1),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::CategoriaRenombrada(CategoriaRenombrada {
            id: uuid_n(502),
            categoria_id: cat_id.to_string(),
            nuevo_nombre: "Final".to_string(),
            timestamp: ts(2),
            dispositivo_origen: "dev-b".to_string(),
        }),
        EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
            id: uuid_n(503),
            categoria_id: cat_id.to_string(),
            monto_limite: dec_usd(100),
            moneda: "USD".to_string(),
            umbral_porcentaje: 80,
            anio_mes: "2026-11".to_string(),
            timestamp: ts(3),
            dispositivo_origen: "dev-a".to_string(),
        }),
        EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
            id: uuid_n(504),
            categoria_id: cat_id.to_string(),
            monto_limite: dec_usd(200),
            moneda: "USD".to_string(),
            umbral_porcentaje: 90,
            anio_mes: "2026-11".to_string(),
            timestamp: ts(4),
            dispositivo_origen: "dev-b".to_string(),
        }),
    ];

    let mut eventos_orden_b = eventos_orden_a.clone();
    eventos_orden_b.reverse();
    // También probar con un orden mezclado
    eventos_orden_a.swap(0, 2);

    assert_eq!(
        proyectar_categorias(&eventos_orden_a),
        proyectar_categorias(&eventos_orden_b)
    );
    assert_eq!(
        proyectar_presupuestos_mes(&eventos_orden_a, "2026-11"),
        proyectar_presupuestos_mes(&eventos_orden_b, "2026-11")
    );
}
