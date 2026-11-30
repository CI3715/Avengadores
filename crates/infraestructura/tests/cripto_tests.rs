use infraestructura::cripto::{
    desempaquetar_archivo_cifrado, empaquetar_archivo_cifrado, HEADER_LEN, MAGIC_BYTES,
    MSG_ERROR_CIFRADO,
};

#[test]
fn test_cripto_ida_y_vuelta_recupera_datos_exactos() {
    let passphrase = "mi_frase_de_paso_segura_123456";
    let contenido_original = b"CC_BACKUP_V1|2026-11-24T12:00:00Z|42\n{\"tipo_evento\":\"CuentaCreada\",\"nombre\":\"Efectivo USD\"}\n";

    let empaquetado = empaquetar_archivo_cifrado(contenido_original, passphrase)
        .expect("El empaquetado cifrado debe ser exitoso");

    // Verificar longitud mínima (73 bytes de header + longitud ciphertext)
    assert!(empaquetado.len() > HEADER_LEN);
    assert_eq!(&empaquetado[0..4], MAGIC_BYTES);

    let descifrado = desempaquetar_archivo_cifrado(&empaquetado, passphrase)
        .expect("El desempaquetado con la frase correcta debe ser exitoso");

    assert_eq!(descifrado, contenido_original);
}

#[test]
fn test_cripto_frase_incorrecta_retorna_error_amigable() {
    let passphrase_correcta = "frase_correcta_super_secreta_123";
    let passphrase_incorrecta = "frase_incorrecta_totalmente_erronea";
    let contenido = b"Datos confidenciales del libro contable";

    let empaquetado =
        empaquetar_archivo_cifrado(contenido, passphrase_correcta).expect("Empaquetado exitoso");

    let resultado = desempaquetar_archivo_cifrado(&empaquetado, passphrase_incorrecta);
    match resultado {
        Err(e) => assert_eq!(e, MSG_ERROR_CIFRADO),
        Ok(_) => panic!("No debe permitir descifrar con frase incorrecta"),
    }
}

#[test]
fn test_cripto_tamper_en_ciphertext_falla_autenticacion() {
    let passphrase = "frase_para_prueba_de_manipulacion";
    let contenido = b"Transferencia bancaria de 1000 USD a Banesco";

    let mut empaquetado =
        empaquetar_archivo_cifrado(contenido, passphrase).expect("Empaquetado exitoso");

    // Alterar un byte en el área de payload cifrado
    let indice_alterar = HEADER_LEN + 5;
    assert!(indice_alterar < empaquetado.len());
    empaquetado[indice_alterar] ^= 0xFF; // Invertir bits del byte

    let resultado = desempaquetar_archivo_cifrado(&empaquetado, passphrase);
    match resultado {
        Err(e) => assert_eq!(e, MSG_ERROR_CIFRADO),
        Ok(_) => {
            panic!("El cifrado autenticado Poly1305 debió detectar la alteración del ciphertext")
        }
    }
}

#[test]
fn test_cripto_tamper_en_nonce_o_salt_falla_autenticacion() {
    let passphrase = "frase_para_prueba_de_cabecera";
    let contenido = b"Saldos patrimoniales inmutables";

    let mut empaquetado =
        empaquetar_archivo_cifrado(contenido, passphrase).expect("Empaquetado exitoso");

    // Alterar un byte en la sal (índice 20)
    empaquetado[20] ^= 0x01;
    let res_sal = desempaquetar_archivo_cifrado(&empaquetado, passphrase);
    assert_eq!(res_sal.unwrap_err(), MSG_ERROR_CIFRADO);

    // Restaurar y alterar un byte en el nonce (índice 55)
    empaquetado[20] ^= 0x01;
    empaquetado[55] ^= 0x01;
    let res_nonce = desempaquetar_archivo_cifrado(&empaquetado, passphrase);
    assert_eq!(res_nonce.unwrap_err(), MSG_ERROR_CIFRADO);
}

#[test]
fn test_cripto_version_no_soportada_explica_error() {
    let passphrase = "frase_de_prueba_de_version";
    let contenido = b"Payload de prueba de version";

    let mut empaquetado =
        empaquetar_archivo_cifrado(contenido, passphrase).expect("Empaquetado exitoso");

    // Cambiar versión a 0x02
    empaquetado[4] = 0x02;

    let resultado = desempaquetar_archivo_cifrado(&empaquetado, passphrase);
    match resultado {
        Err(msg) => {
            assert!(msg.contains("Versión de formato no soportada"));
            assert!(msg.contains("versión 2"));
        }
        Ok(_) => panic!("Debe rechazar versiones no soportadas"),
    }
}

#[test]
fn test_cripto_privacidad_la_cabecera_no_revela_datos_del_libro() {
    let passphrase = "frase_para_prueba_de_privacidad";
    let palabra_clave = "COMPRA_RESTAURANTE_MERCADONA";
    let contenido = format!("MovimientoRegistrado: {}", palabra_clave);

    let empaquetado =
        empaquetar_archivo_cifrado(contenido.as_bytes(), passphrase).expect("Empaquetado exitoso");

    // Los primeros 73 bytes de cabecera solo deben contener magic bytes, versión, parámetros, sal y nonce
    let cabecera = &empaquetado[0..HEADER_LEN];
    let cabecera_str = String::from_utf8_lossy(cabecera);

    assert!(
        !cabecera_str.contains(palabra_clave),
        "La cabecera jamás debe revelar datos o strings del libro (RF-INT-06 / INV-16)"
    );
}

#[test]
fn test_cripto_archivo_demasiado_corto_o_invalido() {
    let passphrase = "frase_para_prueba_tamano";
    let buffer_corto = b"CCBK\x01\x00";

    let res = desempaquetar_archivo_cifrado(buffer_corto, passphrase);
    assert_eq!(res.unwrap_err(), MSG_ERROR_CIFRADO);

    let buffer_magic_invalido = vec![0u8; 100];
    let res_magic = desempaquetar_archivo_cifrado(&buffer_magic_invalido, passphrase);
    assert_eq!(res_magic.unwrap_err(), MSG_ERROR_CIFRADO);
}
