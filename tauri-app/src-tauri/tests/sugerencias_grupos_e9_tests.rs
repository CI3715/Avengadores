use std::fs;
use std::sync::Mutex;
use std::time::Instant;

use aplicacion::casos_de_uso::{ExportarLibroUseCase, ImportarLibroUseCase};
use aplicacion::dtos::{ConfigurarExportacionDto, ImportarLibroDto};
use aplicacion::puertos::RepositorioLibro;
use aplicacion::{proyectar_categorias, proyectar_presupuesto_vigente, OrigenSugerencia};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use dominio::{
    CategoriaArchivada, CategoriaCreada, CategoriaEliminada, CategoriaRenombrada, CodigoMoneda,
    CuentaCreada, EventoLibro, GastoDeGrupoAplicado, Monto, MovimientoRegistrado,
    PresupuestoDefinido, PresupuestoQuitado, TipoCategoria, TipoCuenta, TipoMovimiento,
    CATEGORIA_GRUPO_POR_DEFECTO,
};
use infraestructura::{CifradorXChaCha20, GeneradorIdUuid, RelojSistema, RepositorioSqlite};
use rust_decimal::Decimal;
use tauri_app_lib::adaptadores::TransporteCarpetaCompartida;
use tauri_app_lib::servicios_remotos::{CambioEventoRemoto, ClienteServidor};
use tauri_app_lib::sincronizacion::{
    asociar_grupo_cuenta, despachar_partes_pendientes_grupo, guardar_parte_pendiente,
    inicializar_tablas_locales, OrquestadorSincronizacion,
};
use tauri_app_lib::{
    configurar_categoria_grupo_en_estado, obtener_categoria_grupo_en_estado,
    sugerir_categoria_en_estado, AppState,
};
use uuid::Uuid;

fn ts(seg: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(1_764_500_000 + seg, 0).unwrap()
}

fn crear_app_state_memoria() -> AppState {
    let repo = RepositorioSqlite::abrir_en_memoria().unwrap();
    {
        let conn = repo.conexion_mutex().lock().unwrap();
        inicializar_tablas_locales(&conn).unwrap();
    }
    AppState {
        repo: Mutex::new(repo),
        reloj: RelojSistema,
        generador_id: GeneradorIdUuid,
        dispositivo: "nodo-test-e9".to_string(),
        cliente_servidor: ClienteServidor::default(),
        indice_sugerencias: Mutex::new(None),
    }
}

#[test]
fn app_state_sugerencia_50k_menor_a_200ms_e_invalidacion_reactiva() {
    let state = crear_app_state_memoria();
    let cuenta_id = Uuid::from_u128(1);
    let sub_mercado = Uuid::from_u128(10);

    // Insertar 50.000 movimientos directamente en una sola transacción SQLite para preparar el escenario rápido
    {
        let repo = state.repo.lock().unwrap();
        let mut conn = repo.conexion_mutex().lock().unwrap();
        let tx = conn.transaction().unwrap();

        let cat_ev = EventoLibro::CategoriaCreada(CategoriaCreada {
            id: sub_mercado,
            nombre: "Mercado".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(1),
            dispositivo_origen: "nodo-test-e9".to_string(),
        });
        tx.execute(
            "INSERT INTO eventos_libro (id, tipo, timestamp, dispositivo_origen, payload) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                cat_ev.id().to_string(),
                cat_ev.tipo_str(),
                cat_ev.timestamp().to_rfc3339(),
                cat_ev.dispositivo_origen(),
                serde_json::to_string(&cat_ev).unwrap()
            ],
        )
        .unwrap();

        {
            let mut stmt = tx
                .prepare("INSERT INTO eventos_libro (id, tipo, timestamp, dispositivo_origen, payload) VALUES (?1, ?2, ?3, ?4, ?5)")
                .unwrap();

            for i in 0..50_000u32 {
                let (cat_id, desc) = if i == 49_999 {
                    (sub_mercado.to_string(), "Mercado del sábado".to_string())
                } else {
                    (
                        "cat-serv".to_string(),
                        format!("Pago servicio mensual recibo {}", i),
                    )
                };
                let mov = EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
                    id: Uuid::from_u128(1_000 + i as u128),
                    cuenta_id,
                    tipo: TipoMovimiento::Gasto,
                    monto: Monto::nuevo(Decimal::new(1500, 2), CodigoMoneda::USD).unwrap(),
                    categoria_id: cat_id,
                    descripcion: desc,
                    fecha: NaiveDate::from_ymd_opt(2026, 11, 15).unwrap(),
                    timestamp: ts(100 + i as i64),
                    dispositivo_origen: "nodo-test-e9".to_string(),
                });
                stmt.execute(rusqlite::params![
                    mov.id().to_string(),
                    mov.tipo_str(),
                    mov.timestamp().to_rfc3339(),
                    mov.dispositivo_origen(),
                    serde_json::to_string(&mov).unwrap()
                ])
                .unwrap();
            }
        }
        tx.commit().unwrap();
    }

    // Calentar/construir índice en la primera consulta
    let primera = sugerir_categoria_en_estado(&state, "MERCADO DEL SÁBADO")
        .unwrap()
        .expect("debe encontrar coincidencia exacta");
    assert_eq!(primera.etiqueta_completa, "Alimentación > Mercado");

    // Certificar que las consultas sobre el índice en AppState responden muy por debajo de 200 ms con 50k movimientos
    let inicio = Instant::now();
    let sugerencia = sugerir_categoria_en_estado(&state, "mercado")
        .unwrap()
        .expect("debe sugerir por palabra en común");
    let duracion_ms = inicio.elapsed().as_millis();
    assert!(
        duracion_ms < 200,
        "Sugerencia en AppState con 50k movimientos tardó {} ms (debe ser < 200 ms)",
        duracion_ms
    );
    assert_eq!(sugerencia.etiqueta_completa, "Alimentación > Mercado");

    // Verificar que al mutar categorías (ej. archivar sub_mercado), el índice se invalida/actualiza automáticamente
    {
        let mut repo = state.repo.lock().unwrap();
        repo.guardar_evento(&EventoLibro::CategoriaArchivada(CategoriaArchivada {
            id: Uuid::from_u128(999_999),
            categoria_id: sub_mercado.to_string(),
            timestamp: ts(900_000),
            dispositivo_origen: "nodo-test-e9".to_string(),
        }))
        .unwrap();
    }

    // Ahora "mercado" ya no puede sugerir la subcategoría archivada, sino caer al padre activo por diccionario
    let tras_archivar = sugerir_categoria_en_estado(&state, "mercado")
        .unwrap()
        .unwrap();
    assert_eq!(tras_archivar.etiqueta_completa, "Alimentación");
    assert_eq!(tras_archivar.subcategoria_id, None);
    assert_eq!(tras_archivar.origen, OrigenSugerencia::DiccionarioFabrica);
}

#[test]
fn categoria_por_defecto_en_grupos_validaciones_y_aplicacion_de_partes() {
    let state = crear_app_state_memoria();
    let cuenta_usd = Uuid::from_u128(50);
    let sub_restaurantes = Uuid::from_u128(51);
    let cat_archivada = Uuid::from_u128(52);

    {
        let mut repo = state.repo.lock().unwrap();
        repo.guardar_evento(&EventoLibro::CuentaCreada(CuentaCreada {
            id: Uuid::from_u128(60),
            cuenta_id: cuenta_usd,
            nombre: "Billetera USD".to_string(),
            tipo: TipoCuenta::Efectivo,
            moneda: CodigoMoneda::USD,
            saldo_inicial: Decimal::new(50_000, 2),
            fecha_contable: None,
            timestamp: ts(1),
            dispositivo_origen: "nodo-test-e9".to_string(),
        }))
        .unwrap();
        repo.guardar_evento(&EventoLibro::CategoriaCreada(CategoriaCreada {
            id: sub_restaurantes,
            nombre: "Restaurantes".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(2),
            dispositivo_origen: "nodo-test-e9".to_string(),
        }))
        .unwrap();
        repo.guardar_evento(&EventoLibro::CategoriaCreada(CategoriaCreada {
            id: cat_archivada,
            nombre: "Obsoleta".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: None,
            timestamp: ts(3),
            dispositivo_origen: "nodo-test-e9".to_string(),
        }))
        .unwrap();
        repo.guardar_evento(&EventoLibro::CategoriaArchivada(CategoriaArchivada {
            id: Uuid::from_u128(61),
            categoria_id: cat_archivada.to_string(),
            timestamp: ts(4),
            dispositivo_origen: "nodo-test-e9".to_string(),
        }))
        .unwrap();
    }

    // 1. Por defecto un grupo usa 'cat-otros'
    let cfg_inicial = obtener_categoria_grupo_en_estado(&state, "grp-amigos").unwrap();
    assert_eq!(cfg_inicial.categoria_id, CATEGORIA_GRUPO_POR_DEFECTO);

    // 2. Rechazar categoría de ingreso, categoría archivada y categoría inexistente
    assert_eq!(
        configurar_categoria_grupo_en_estado(&state, "grp-amigos", Some("cat-salario"))
            .unwrap_err()
            .campo,
        "categoria_id"
    );
    assert_eq!(
        configurar_categoria_grupo_en_estado(
            &state,
            "grp-amigos",
            Some(&cat_archivada.to_string())
        )
        .unwrap_err()
        .campo,
        "categoria_id"
    );
    assert_eq!(
        configurar_categoria_grupo_en_estado(&state, "grp-amigos", Some("cat-no-existe"))
            .unwrap_err()
            .campo,
        "categoria_id"
    );

    // 3. Despachar primera parte sin elegir categoría -> queda en 'cat-otros'
    {
        let ev_1 = CambioEventoRemoto {
            id: "srv-ev-1".to_string(),
            posicion: 1,
            grupo_id: "grp-amigos".to_string(),
            gasto_id: "g1".to_string(),
            nombre_grupo: "Amigos".to_string(),
            concepto: "Taxi aeropuerto".to_string(),
            monto: Decimal::new(1250, 2),
            moneda: "USD".to_string(),
            fecha: "2026-11-10".to_string(),
            incluye_redondeo: false,
            creado_en: "2026-11-10T12:00:00Z".to_string(),
        };
        let mut repo = state.repo.lock().unwrap();
        {
            let conn = repo.conexion_mutex().lock().unwrap();
            asociar_grupo_cuenta(&conn, "grp-amigos", &cuenta_usd.to_string()).unwrap();
            guardar_parte_pendiente(
                &conn,
                &ev_1.id,
                &ev_1.grupo_id,
                &serde_json::to_string(&ev_1).unwrap(),
            )
            .unwrap();
        }
        let aplicadas = despachar_partes_pendientes_grupo(
            &mut repo,
            &state.reloj,
            &state.generador_id,
            &state.dispositivo,
            "alejandro",
            "grp-amigos",
            &cuenta_usd.to_string(),
        )
        .unwrap();
        assert_eq!(aplicadas, 1);
    }

    // 4. Configurar subcategoría Restaurantes para el grupo y despachar segunda parte:
    // la primera conserva 'cat-otros' y la nueva recibe sub_restaurantes
    let cfg_nueva = configurar_categoria_grupo_en_estado(
        &state,
        "grp-amigos",
        Some(&sub_restaurantes.to_string()),
    )
    .unwrap();
    assert_eq!(cfg_nueva.categoria_id, sub_restaurantes.to_string());

    {
        let ev_2 = CambioEventoRemoto {
            id: "srv-ev-2".to_string(),
            posicion: 2,
            grupo_id: "grp-amigos".to_string(),
            gasto_id: "g2".to_string(),
            nombre_grupo: "Amigos".to_string(),
            concepto: "Cena sushi".to_string(),
            monto: Decimal::new(2500, 2),
            moneda: "USD".to_string(),
            fecha: "2026-11-11".to_string(),
            incluye_redondeo: false,
            creado_en: "2026-11-11T20:00:00Z".to_string(),
        };
        let mut repo = state.repo.lock().unwrap();
        {
            let conn = repo.conexion_mutex().lock().unwrap();
            guardar_parte_pendiente(
                &conn,
                &ev_2.id,
                &ev_2.grupo_id,
                &serde_json::to_string(&ev_2).unwrap(),
            )
            .unwrap();
        }
        let aplicadas = despachar_partes_pendientes_grupo(
            &mut repo,
            &state.reloj,
            &state.generador_id,
            &state.dispositivo,
            "alejandro",
            "grp-amigos",
            &cuenta_usd.to_string(),
        )
        .unwrap();
        assert_eq!(aplicadas, 1);

        let eventos = repo.listar_eventos().unwrap();
        let cuotas: Vec<&GastoDeGrupoAplicado> = eventos
            .iter()
            .filter_map(|e| match e {
                EventoLibro::GastoDeGrupoAplicado(g) => Some(g),
                _ => None,
            })
            .collect();
        assert_eq!(cuotas.len(), 2);
        assert_eq!(cuotas[0].evento_servidor_id, "srv-ev-1");
        assert_eq!(cuotas[0].categoria_efectiva(), "cat-otros");
        assert_eq!(cuotas[1].evento_servidor_id, "srv-ev-2");
        assert_eq!(
            cuotas[1].categoria_efectiva(),
            sub_restaurantes.to_string().as_str()
        );
    }
}

#[test]
fn exportacion_ccbk_y_sincronizacion_multidispositivo_con_todos_los_eventos_entrega_9() {
    let temp_dir =
        std::env::temp_dir().join(format!("cc_sync_e9_test_{}", Uuid::new_v4().simple()));
    fs::create_dir_all(&temp_dir).unwrap();

    let frase_paso = "frase-secreta-entrega9-segura";
    let repo_a = RepositorioSqlite::abrir_en_memoria().unwrap();
    let mut repo_b_import = RepositorioSqlite::abrir_en_memoria().unwrap();
    let repo_c_sync = RepositorioSqlite::abrir_en_memoria().unwrap();

    let cuenta_id = Uuid::from_u128(500);
    let sub_mercado = Uuid::from_u128(501);
    let sub_temporal = Uuid::from_u128(502);
    let sub_delivery = Uuid::from_u128(503);

    let eventos_e9 = vec![
        EventoLibro::CuentaCreada(CuentaCreada {
            id: Uuid::from_u128(600),
            cuenta_id,
            nombre: "Cuenta VES".to_string(),
            tipo: TipoCuenta::Banco,
            moneda: CodigoMoneda::de_str("VES").unwrap(),
            saldo_inicial: Decimal::new(10_000_000, 2),
            fecha_contable: None,
            timestamp: ts(1),
            dispositivo_origen: "disp-a".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: sub_mercado,
            nombre: "Mercado".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(2),
            dispositivo_origen: "disp-a".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: sub_temporal,
            nombre: "Temporal".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(3),
            dispositivo_origen: "disp-a".to_string(),
        }),
        EventoLibro::CategoriaCreada(CategoriaCreada {
            id: sub_delivery,
            nombre: "Delivery".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: Some("cat-alim".to_string()),
            timestamp: ts(4),
            dispositivo_origen: "disp-a".to_string(),
        }),
        EventoLibro::CategoriaRenombrada(CategoriaRenombrada {
            id: Uuid::from_u128(601),
            categoria_id: sub_mercado.to_string(),
            nuevo_nombre: "Supermercado".to_string(),
            timestamp: ts(5),
            dispositivo_origen: "disp-a".to_string(),
        }),
        EventoLibro::CategoriaEliminada(CategoriaEliminada {
            id: Uuid::from_u128(602),
            categoria_id: sub_temporal.to_string(),
            timestamp: ts(6),
            dispositivo_origen: "disp-a".to_string(),
        }),
        EventoLibro::PresupuestoDefinido(PresupuestoDefinido {
            id: Uuid::from_u128(603),
            categoria_id: "cat-alim".to_string(),
            monto_limite: Decimal::new(6_000_000, 2),
            moneda: "VES".to_string(),
            umbral_porcentaje: 80,
            anio_mes: "2026-11".to_string(),
            timestamp: ts(7),
            dispositivo_origen: "disp-a".to_string(),
        }),
        EventoLibro::PresupuestoQuitado(PresupuestoQuitado {
            id: Uuid::from_u128(604),
            categoria_id: "cat-alim".to_string(),
            anio_mes: "2026-12".to_string(),
            timestamp: ts(8),
            dispositivo_origen: "disp-a".to_string(),
        }),
        EventoLibro::MovimientoRegistrado(MovimientoRegistrado {
            id: Uuid::from_u128(605),
            cuenta_id,
            tipo: TipoMovimiento::Gasto,
            monto: Monto::nuevo(
                Decimal::new(2_000_000, 2),
                CodigoMoneda::de_str("VES").unwrap(),
            )
            .unwrap(),
            categoria_id: sub_mercado.to_string(),
            descripcion: "Mercado del sábado".to_string(),
            fecha: NaiveDate::from_ymd_opt(2026, 11, 3).unwrap(),
            timestamp: ts(9),
            dispositivo_origen: "disp-a".to_string(),
        }),
        EventoLibro::CategoriaArchivada(CategoriaArchivada {
            id: Uuid::from_u128(606),
            categoria_id: sub_delivery.to_string(),
            timestamp: ts(10),
            dispositivo_origen: "disp-a".to_string(),
        }),
        EventoLibro::GastoDeGrupoAplicado(GastoDeGrupoAplicado {
            id: Uuid::from_u128(607),
            evento_servidor_id: "srv-e9-1".to_string(),
            grupo_id: "grp-familia".to_string(),
            gasto_id: "gst-mercado".to_string(),
            cuenta_id,
            monto: Monto::nuevo(
                Decimal::new(500_000, 2),
                CodigoMoneda::de_str("VES").unwrap(),
            )
            .unwrap(),
            descripcion: "Familia · Compra conjunta".to_string(),
            fecha: NaiveDate::from_ymd_opt(2026, 11, 8).unwrap(),
            incluye_redondeo: false,
            categoria_id: Some(sub_mercado.to_string()),
            timestamp: ts(11),
            dispositivo_origen: "servidor".to_string(),
        }),
    ];

    {
        let mut repo_mut = repo_a;
        for ev in &eventos_e9 {
            repo_mut.guardar_evento(ev).unwrap();
        }

        // Parte A: Exportar e importar respaldo cifrado .ccbk
        let cifrador = CifradorXChaCha20;
        let exportado = ExportarLibroUseCase::nuevo(&repo_mut, &RelojSistema)
            .con_cifrador(&cifrador)
            .ejecutar(ConfigurarExportacionDto {
                frase_de_paso: Some(frase_paso.to_string()),
            })
            .unwrap();
        assert!(exportado.cifrado);
        assert_eq!(exportado.cantidad_eventos, eventos_e9.len());

        let resumen_imp = ImportarLibroUseCase::nuevo(&mut repo_b_import)
            .con_cifrador(&cifrador)
            .ejecutar(ImportarLibroDto {
                bytes: exportado.bytes,
                frase_de_paso: Some(frase_paso.to_string()),
            })
            .unwrap();
        assert_eq!(resumen_imp.nuevos, eventos_e9.len());
        assert_eq!(resumen_imp.rechazados.len(), 0);

        // Parte B: Sincronizar entre Dispositivo A y Dispositivo C vía TransporteCarpetaCompartida
        {
            let conn_a = repo_mut.conexion_mutex().lock().unwrap();
            inicializar_tablas_locales(&conn_a).unwrap();
            let transporte_a = TransporteCarpetaCompartida::nuevo(&temp_dir, "disp-a");
            let orq_a =
                OrquestadorSincronizacion::nuevo(transporte_a, "disp-a", Some(frase_paso.into()));
            let inf_a = orq_a.sincronizar_ahora(&conn_a).unwrap();
            assert_eq!(inf_a.enviados, eventos_e9.len());
            assert_eq!(inf_a.rechazados, 0);
        }

        {
            let conn_c = repo_c_sync.conexion_mutex().lock().unwrap();
            inicializar_tablas_locales(&conn_c).unwrap();
            let transporte_c = TransporteCarpetaCompartida::nuevo(&temp_dir, "disp-c");
            let orq_c =
                OrquestadorSincronizacion::nuevo(transporte_c, "disp-c", Some(frase_paso.into()));
            let inf_c = orq_c.sincronizar_ahora(&conn_c).unwrap();
            assert_eq!(inf_c.recibidos, eventos_e9.len());
            assert_eq!(inf_c.rechazados, 0);
        }

        // Verificar convergencia idéntica de proyecciones E9 en los 3 repositorios
        let evs_a = repo_mut.listar_eventos().unwrap();
        let evs_b = repo_b_import.listar_eventos().unwrap();
        let evs_c = repo_c_sync.listar_eventos().unwrap();

        assert_eq!(proyectar_categorias(&evs_a), proyectar_categorias(&evs_b));
        assert_eq!(proyectar_categorias(&evs_a), proyectar_categorias(&evs_c));
        assert_eq!(
            proyectar_presupuesto_vigente(&evs_a, "cat-alim", "2026-11"),
            proyectar_presupuesto_vigente(&evs_c, "cat-alim", "2026-11")
        );
        assert_eq!(
            proyectar_presupuesto_vigente(&evs_c, "cat-alim", "2026-12"),
            None
        );
    }

    let _ = fs::remove_dir_all(&temp_dir);
}
