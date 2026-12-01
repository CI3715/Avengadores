use chrono::Utc;
use dominio::{
    buscar_categoria_base, normalizar_texto, validar_anio_mes, validar_eliminacion_categoria,
    validar_hermanas_sin_duplicado, validar_jerarquia_categoria, validar_nombre_categoria,
    validar_parametros_presupuesto, Categoria, CategoriaArchivada, CategoriaCreada,
    CategoriaEliminada, CategoriaRenombrada, ErrorDominio, EventoLibro, GastoDeGrupoAplicado,
    PresupuestoDefinido, PresupuestoQuitado, TipoCategoria, CATEGORIA_GRUPO_POR_DEFECTO,
    UMBRAL_PORCENTAJE_POR_DEFECTO,
};
use rust_decimal::Decimal;
use uuid::Uuid;

#[test]
fn test_normalizar_texto_casos_especificacion() {
    assert_eq!(
        normalizar_texto("Mercado del Sábado!"),
        "mercado del sabado"
    );
    assert_eq!(normalizar_texto("MERCADO DEL SÁBADO"), "mercado del sabado");
    assert_eq!(
        normalizar_texto("  Café,   té y ñandú! "),
        "cafe te y nandu"
    );
    assert_eq!(
        normalizar_texto("Ünicode · Áéíóú 2026"),
        "unicode aeiou 2026"
    );
    assert_eq!(normalizar_texto("   --- !!!   "), "");
}

#[test]
fn test_jerarquia_2_niveles_y_herencia_de_tipo() {
    let padre_gasto = buscar_categoria_base("cat-alim").unwrap();
    let sub_mercado =
        Categoria::nueva_subcategoria("sub-mercado".into(), "  Mercado  ".into(), &padre_gasto)
            .expect("Subcategoría válida");

    assert_eq!(sub_mercado.nombre, "Mercado");
    assert_eq!(sub_mercado.tipo, TipoCategoria::Gasto);
    assert_eq!(sub_mercado.padre_id.as_deref(), Some("cat-alim"));
    assert!(sub_mercado.es_subcategoria());
    assert!(!sub_mercado.archivada);

    // Padre de ingreso hereda Ingreso
    let padre_ingreso = buscar_categoria_base("cat-salario").unwrap();
    let sub_bonos =
        Categoria::nueva_subcategoria("sub-bonos".into(), "Bonos".into(), &padre_ingreso)
            .expect("Subcategoría de ingreso válida");
    assert_eq!(sub_bonos.tipo, TipoCategoria::Ingreso);

    // Prohibido 3er nivel
    let err_3er_nivel =
        Categoria::nueva_subcategoria("sub-n3".into(), "Nieto".into(), &sub_mercado)
            .expect_err("Debe rechazar 3er nivel");
    assert_eq!(err_3er_nivel, ErrorDominio::CategoriaTercerNivel);
    assert_eq!(err_3er_nivel.campo(), "padre_id");

    // Prohibido tipo distinto al padre
    let err_tipo = validar_jerarquia_categoria(Some(&padre_gasto), Some(TipoCategoria::Ingreso))
        .expect_err("Debe rechazar tipo distinto");
    assert_eq!(
        err_tipo,
        ErrorDominio::TipoSubcategoriaInvalido {
            esperado: TipoCategoria::Gasto
        }
    );
    assert_eq!(err_tipo.campo(), "tipo");
}

#[test]
fn test_nombre_vacio_y_hermanas_duplicadas() {
    let err_vacio = validar_nombre_categoria("  !!!  ").expect_err("Debe rechazar nombre vacío");
    assert!(matches!(
        err_vacio,
        ErrorDominio::CategoriaInvalida {
            campo: "nombre",
            ..
        }
    ));

    let existentes = vec![
        Categoria {
            id: "sub-1".into(),
            nombre: "Mercado".into(),
            es_personalizada: true,
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".into()),
            archivada: false,
        },
        Categoria {
            id: "sub-2".into(),
            nombre: "Otros".into(),
            es_personalizada: true,
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-trans".into()),
            archivada: false,
        },
    ];

    // Misma madre, distinto caso/acento/signo -> rechaza hermana duplicada
    let err_dup = validar_hermanas_sin_duplicado("Mercadó!", Some("cat-alim"), &existentes, None)
        .expect_err("Debe rechazar hermana duplicada");
    assert!(matches!(
        err_dup,
        ErrorDominio::CategoriaHermanaDuplicada {
            campo: "nombre",
            ..
        }
    ));

    // Distinta madre -> permitido
    validar_hermanas_sin_duplicado("Mercado", Some("cat-trans"), &existentes, None)
        .expect("Mismo nombre bajo distinto padre debe permitirse");

    // Renombrar la misma categoría (excluir_id) -> permitido
    validar_hermanas_sin_duplicado("Mercado", Some("cat-alim"), &existentes, Some("sub-1"))
        .expect("Excluyendo su propio ID debe permitirse");
}

#[test]
fn test_validacion_eliminacion_categoria() {
    let base = buscar_categoria_base("cat-alim").unwrap();
    assert_eq!(
        validar_eliminacion_categoria(&base, false, false),
        Err(ErrorDominio::CategoriaBaseInmutable)
    );

    let custom =
        Categoria::nueva_personalizada("cat-1".into(), "Mascotas".into(), TipoCategoria::Gasto);
    assert_eq!(
        validar_eliminacion_categoria(&custom, true, false),
        Err(ErrorDominio::CategoriaConMovimientosOPresupuesto)
    );
    assert_eq!(
        validar_eliminacion_categoria(&custom, false, true),
        Err(ErrorDominio::CategoriaConMovimientosOPresupuesto)
    );
    assert_eq!(validar_eliminacion_categoria(&custom, false, false), Ok(()));
}

#[test]
fn test_validaciones_presupuesto() {
    assert_eq!(UMBRAL_PORCENTAJE_POR_DEFECTO, 80);

    // Válido incluyendo extremos 1 y 99
    assert_eq!(
        validar_parametros_presupuesto(Decimal::new(6000000, 2), 80, TipoCategoria::Gasto),
        Ok(())
    );
    assert_eq!(
        validar_parametros_presupuesto(Decimal::new(1, 2), 1, TipoCategoria::Gasto),
        Ok(())
    );
    assert_eq!(
        validar_parametros_presupuesto(Decimal::new(1, 2), 99, TipoCategoria::Gasto),
        Ok(())
    );

    // Límite <= 0
    assert_eq!(
        validar_parametros_presupuesto(Decimal::ZERO, 80, TipoCategoria::Gasto),
        Err(ErrorDominio::PresupuestoLimiteInvalido)
    );
    assert_eq!(
        validar_parametros_presupuesto(Decimal::new(-100, 2), 80, TipoCategoria::Gasto),
        Err(ErrorDominio::PresupuestoLimiteInvalido)
    );
    assert_eq!(
        ErrorDominio::PresupuestoLimiteInvalido.campo(),
        "monto_limite"
    );

    // Umbral fuera de 1..=99
    assert_eq!(
        validar_parametros_presupuesto(Decimal::new(100, 0), 0, TipoCategoria::Gasto),
        Err(ErrorDominio::PresupuestoUmbralInvalido)
    );
    assert_eq!(
        validar_parametros_presupuesto(Decimal::new(100, 0), 100, TipoCategoria::Gasto),
        Err(ErrorDominio::PresupuestoUmbralInvalido)
    );
    assert_eq!(
        ErrorDominio::PresupuestoUmbralInvalido.campo(),
        "umbral_porcentaje"
    );

    // Categoría de ingreso
    assert_eq!(
        validar_parametros_presupuesto(Decimal::new(100, 0), 80, TipoCategoria::Ingreso),
        Err(ErrorDominio::PresupuestoEnCategoriaIngreso)
    );
    assert_eq!(
        ErrorDominio::PresupuestoEnCategoriaIngreso.campo(),
        "categoria_id"
    );

    // Formato anio_mes
    assert!(validar_anio_mes("2026-11").is_ok());
    assert!(validar_anio_mes("2026-00").is_err());
    assert!(validar_anio_mes("2026-13").is_err());
    assert!(validar_anio_mes("26-11").is_err());
}

#[test]
fn test_deserializacion_retrocompatible_sin_campos_entrega_9() {
    let json_categoria_antigua = r#"{
        "tipo_evento": "CategoriaCreada",
        "datos": {
            "id": "11111111-1111-1111-1111-111111111111",
            "nombre": "Mascotas",
            "timestamp": "2026-10-15T12:00:00Z",
            "dispositivo_origen": "laptop"
        }
    }"#;
    let ev_cat: EventoLibro =
        serde_json::from_str(json_categoria_antigua).expect("Deserializar CategoriaCreada antigua");
    match ev_cat {
        EventoLibro::CategoriaCreada(cat) => {
            assert_eq!(cat.nombre, "Mascotas");
            assert_eq!(cat.tipo, TipoCategoria::Gasto);
            assert_eq!(cat.padre_id, None);
        }
        other => panic!("Se esperaba CategoriaCreada, se obtuvo {:?}", other),
    }

    let json_gasto_grupo_antiguo = r#"{
        "tipo_evento": "GastoDeGrupoAplicado",
        "datos": {
            "id": "22222222-2222-2222-2222-222222222222",
            "evento_servidor_id": "srv-1",
            "grupo_id": "grp-1",
            "gasto_id": "gasto-1",
            "cuenta_id": "33333333-3333-3333-3333-333333333333",
            "monto": { "cantidad": "15.00", "moneda": "USD" },
            "descripcion": "Almuerzo",
            "fecha": "2026-10-20",
            "incluye_redondeo": false,
            "timestamp": "2026-10-20T14:00:00Z",
            "dispositivo_origen": "servidor"
        }
    }"#;
    let ev_grupo: EventoLibro = serde_json::from_str(json_gasto_grupo_antiguo)
        .expect("Deserializar GastoDeGrupoAplicado antiguo");
    match ev_grupo {
        EventoLibro::GastoDeGrupoAplicado(g) => {
            assert_eq!(g.categoria_id, None);
            assert_eq!(g.categoria_efectiva(), CATEGORIA_GRUPO_POR_DEFECTO);
            assert_eq!(g.categoria_efectiva(), "cat-otros");
        }
        other => panic!("Se esperaba GastoDeGrupoAplicado, se obtuvo {:?}", other),
    }
}

#[test]
fn test_serializacion_roundtrip_nuevos_eventos_entrega_9() {
    let ts = Utc::now();
    let eventos = vec![
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: Uuid::new_v4(),
            nombre: "Delivery".into(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".into()),
            timestamp: ts,
            dispositivo_origen: "pc".into(),
        }),
        EventoLibro::CategoriaRenombrada(CategoriaRenombrada {
            id: Uuid::new_v4(),
            categoria_id: "cat-custom".into(),
            nuevo_nombre: "Delivery Express".into(),
            timestamp: ts,
            dispositivo_origen: "pc".into(),
        }),
        EventoLibro::CategoriaArchivada(CategoriaArchivada {
            id: Uuid::new_v4(),
            categoria_id: "cat-custom".into(),
            timestamp: ts,
            dispositivo_origen: "pc".into(),
        }),
        EventoLibro::CategoriaEliminada(CategoriaEliminada {
            id: Uuid::new_v4(),
            categoria_id: "cat-sin-uso".into(),
            timestamp: ts,
            dispositivo_origen: "pc".into(),
        }),
        EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
            id: Uuid::new_v4(),
            categoria_id: "cat-alim".into(),
            monto_limite: Decimal::new(6000000, 2),
            moneda: "VES".into(),
            umbral_porcentaje: 80,
            anio_mes: "2026-11".into(),
            timestamp: ts,
            dispositivo_origen: "pc".into(),
        }),
        EventoLibro::PresupuestoQuitado(PresupuestoQuitado {
            id: Uuid::new_v4(),
            categoria_id: "cat-alim".into(),
            anio_mes: "2026-12".into(),
            timestamp: ts,
            dispositivo_origen: "pc".into(),
        }),
        EventoLibro::GastoDeGrupoAplicado(GastoDeGrupoAplicado {
            id: Uuid::new_v4(),
            evento_servidor_id: "srv-2".into(),
            grupo_id: "grp-1".into(),
            gasto_id: "gasto-2".into(),
            cuenta_id: Uuid::new_v4(),
            monto: dominio::Monto::nuevo(Decimal::new(2000, 2), dominio::CodigoMoneda::USD)
                .unwrap(),
            descripcion: "Cena".into(),
            fecha: chrono::NaiveDate::from_ymd_opt(2026, 11, 10).unwrap(),
            incluye_redondeo: false,
            categoria_id: Some("cat-alim".into()),
            timestamp: ts,
            dispositivo_origen: "servidor".into(),
        }),
    ];

    for ev in eventos {
        let json = serde_json::to_string(&ev).expect("Serializar evento");
        let parsed: EventoLibro = serde_json::from_str(&json).expect("Deserializar evento");
        assert_eq!(parsed, ev);
        assert_eq!(parsed.tipo_str(), ev.tipo_str());
    }
}
