use aplicacion::casos_de_uso::derivar_uuid_cuota_servidor;
use chrono::NaiveDate;
use dominio::{
    fusionar_evento, CodigoMoneda, EventoLibro, GastoDeGrupoAplicado, Monto, ResultadoFusion,
};
use rust_decimal::Decimal;
use std::collections::HashMap;
use uuid::Uuid;

#[test]
fn test_derivar_uuid_cuota_servidor_es_determinista() {
    let evt_id = "srv_cambio_uuid_999";

    let uuid1 = derivar_uuid_cuota_servidor(evt_id);
    let uuid2 = derivar_uuid_cuota_servidor(evt_id);
    let uuid_con_espacios = derivar_uuid_cuota_servidor(&format!("  {}  ", evt_id));

    assert_eq!(
        uuid1, uuid2,
        "Mismo evento_servidor_id debe producir el mismo UUID v5"
    );
    assert_eq!(
        uuid1, uuid_con_espacios,
        "Trim debe normalizar el identificador"
    );

    let uuid_otro = derivar_uuid_cuota_servidor("srv_cambio_uuid_888");
    assert_ne!(
        uuid1, uuid_otro,
        "Eventos de servidor diferentes deben tener UUIDs distintos"
    );
}

#[test]
fn test_dos_dispositivos_producen_el_mismo_evento_y_fusion_los_deduplica() {
    let cuenta_id = Uuid::new_v4();
    let evento_servidor_id = "srv_cambio_gasto_compartido_001";
    let fecha = NaiveDate::from_ymd_opt(2026, 11, 24).unwrap();
    let timestamp_esperado = fecha.and_hms_opt(0, 0, 0).unwrap().and_utc();
    let uuid_esperado = derivar_uuid_cuota_servidor(evento_servidor_id);

    // Evento construido en Dispositivo 1 (Laptop)
    let evento_laptop = EventoLibro::GastoDeGrupoAplicado(GastoDeGrupoAplicado {
        id: uuid_esperado,
        evento_servidor_id: evento_servidor_id.to_string(),
        grupo_id: "grupo_viaje".to_string(),
        gasto_id: "gasto_cena".to_string(),
        cuenta_id,
        monto: Monto::nuevo(Decimal::new(35, 0), CodigoMoneda::USD).unwrap(),
        descripcion: "Viaje · Cena".to_string(),
        fecha,
        incluye_redondeo: false,
        categoria_id: None,
        timestamp: timestamp_esperado,
        dispositivo_origen: "servidor".to_string(),
    });

    // Evento construido en Dispositivo 2 (Teléfono)
    let evento_telefono = EventoLibro::GastoDeGrupoAplicado(GastoDeGrupoAplicado {
        id: uuid_esperado,
        evento_servidor_id: evento_servidor_id.to_string(),
        grupo_id: "grupo_viaje".to_string(),
        gasto_id: "gasto_cena".to_string(),
        cuenta_id,
        monto: Monto::nuevo(Decimal::new(35, 0), CodigoMoneda::USD).unwrap(),
        descripcion: "Viaje · Cena".to_string(),
        fecha,
        incluye_redondeo: false,
        categoria_id: None,
        timestamp: timestamp_esperado,
        dispositivo_origen: "servidor".to_string(),
    });

    // Certificar igualdad estricta de ambos eventos
    assert_eq!(
        evento_laptop, evento_telefono,
        "Ambos dispositivos deben generar eventos idénticos"
    );

    // Simular que Dispositivo 1 ya tiene el evento en su libro local
    let mut mapa_existentes = HashMap::new();
    mapa_existentes.insert(uuid_esperado, evento_laptop);

    // Dispositivo 1 sincroniza con Dispositivo 2 y recibe evento_telefono
    let resultado = fusionar_evento(&mapa_existentes, evento_telefono);
    assert_eq!(
        resultado,
        ResultadoFusion::YaExistente,
        "La unión de conjuntos debe detectar que el evento ya existe y deduplicarlo limpiamente (INV-13/14)"
    );
}
