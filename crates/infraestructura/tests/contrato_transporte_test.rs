use aplicacion::puertos::TransporteSincronizacion;
use infraestructura::transporte::TransporteEnMemoria;

fn ejecutar_suite_contrato_transporte<T: TransporteSincronizacion>(transporte: &T) {
    let lote_id = "lote_inicial_001";
    let datos = b"CCBK_DATOS_CIFRADOS_DE_PRUEBA_12345";

    // Escritura
    transporte
        .escribir_lote(lote_id, datos)
        .expect("La escritura de lote debe ser exitosa");

    // Publicación
    transporte
        .publicar_cambios()
        .expect("La publicación debe ser exitosa");
}

#[test]
fn test_contrato_escritura_y_lectura_unitaria() {
    let transporte = TransporteEnMemoria::nuevo("dispositivo_laptop");
    ejecutar_suite_contrato_transporte(&transporte);

    let leido = transporte
        .leer_lote("dispositivo_laptop", "lote_inicial_001")
        .expect("Debe leer el lote recién escrito");

    assert_eq!(leido, b"CCBK_DATOS_CIFRADOS_DE_PRUEBA_12345");
}

#[test]
fn test_contrato_listado_de_lotes_y_dispositivos() {
    let transporte = TransporteEnMemoria::nuevo("dispositivo_alpha");

    transporte.escribir_lote("lote_003", b"datos3").unwrap();
    transporte.escribir_lote("lote_001", b"datos1").unwrap();
    transporte.escribir_lote("lote_002", b"datos2").unwrap();

    let lotes = transporte
        .listar_lotes_dispositivo("dispositivo_alpha")
        .unwrap();
    assert_eq!(
        lotes,
        vec!["lote_001", "lote_002", "lote_003"],
        "Los lotes deben estar ordenados"
    );

    let dispositivos = transporte.listar_dispositivos().unwrap();
    assert_eq!(dispositivos, vec!["dispositivo_alpha"]);
}

#[test]
fn test_contrato_simulacion_multi_dispositivo_sin_conflictos() {
    // Medio compartido por dos dispositivos
    let laptop = TransporteEnMemoria::nuevo("laptop");
    let telefono = TransporteEnMemoria::con_medio("telefono", laptop.medio());

    // 1. Laptop publica lotes
    laptop.escribir_lote("lote_001", b"datos_laptop_1").unwrap();
    laptop.escribir_lote("lote_002", b"datos_laptop_2").unwrap();
    laptop.publicar_cambios().unwrap();

    // 2. Telefono ve los dispositivos disponibles en el destino
    let dispositivos = telefono.listar_dispositivos().unwrap();
    assert_eq!(dispositivos, vec!["laptop"]);

    // 3. Telefono lista y lee los lotes remotos de la laptop
    let lotes_remotos = telefono.listar_lotes_dispositivo("laptop").unwrap();
    assert_eq!(lotes_remotos, vec!["lote_001", "lote_002"]);

    let contenido_1 = telefono.leer_lote("laptop", "lote_001").unwrap();
    assert_eq!(contenido_1, b"datos_laptop_1");

    // 4. Telefono escribe su propio lote_001 (mismo nombre de lote, distinta carpeta de dispositivo)
    telefono
        .escribir_lote("lote_001", b"datos_telefono_1")
        .unwrap();
    telefono.publicar_cambios().unwrap();

    // 5. Laptop ve ambos dispositivos
    let dispositivos_actualizados = laptop.listar_dispositivos().unwrap();
    assert_eq!(dispositivos_actualizados, vec!["laptop", "telefono"]);

    // 6. Verificar aislamiento estricto y ausencia de colisión
    let lote_lap = laptop.leer_lote("laptop", "lote_001").unwrap();
    let lote_tel = laptop.leer_lote("telefono", "lote_001").unwrap();

    assert_eq!(lote_lap, b"datos_laptop_1");
    assert_eq!(lote_tel, b"datos_telefono_1");
    assert_ne!(
        lote_lap, lote_tel,
        "Lotes de dispositivos distintos deben estar totalmente aislados"
    );
}

#[test]
fn test_contrato_errores_descriptivos_ante_lotes_inexistentes() {
    let transporte = TransporteEnMemoria::nuevo("nodo_a");
    transporte.escribir_lote("lote_001", b"datos").unwrap();

    // Dispositivo que no existe
    let err_disp = transporte.leer_lote("nodo_fantasma", "lote_001");
    assert!(err_disp.is_err());
    assert!(err_disp.unwrap_err().contains("nodo_fantasma"));

    // Lote que no existe en dispositivo existente
    let err_lote = transporte.leer_lote("nodo_a", "lote_inexistente");
    assert!(err_lote.is_err());
    assert!(err_lote.unwrap_err().contains("lote_inexistente"));
}
