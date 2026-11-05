use server_cc::auth::{generar_token, hashear_password, validar_token, verificar_password};
use server_cc::db::{
    buscar_por_correo, buscar_por_id, buscar_por_username, inicializar_db, insertar_usuario,
    UsuarioDb,
};

#[test]
fn test_argon2_hashing_y_verificacion() {
    let password = "MiClaveSuperSegura2026!";
    let hash = hashear_password(password).expect("No pudo generar hash");

    // RNF-05: El hash debe corresponder a Argon2id y no contener la clave en plano
    assert!(hash.starts_with("$argon2id$"));
    assert!(!hash.contains(password));

    // Verificación exitosa
    assert!(verificar_password(password, &hash));

    // Verificación rechazada ante contraseña incorrecta
    assert!(!verificar_password("ClaveEquivocada123", &hash));

    // Verificación rechazada ante hash corrupto
    assert!(!verificar_password(password, "hash_totalmente_invalido"));
}

#[test]
fn test_argon2_sal_unica_por_usuario() {
    let password = "ContraseñaIdentica123";

    // Dos usuarios con la misma contraseña deben tener hashes distintos por la sal única aleatoria (RNF-05)
    let hash1 = hashear_password(password).expect("Hash 1 falló");
    let hash2 = hashear_password(password).expect("Hash 2 falló");

    assert_ne!(
        hash1, hash2,
        "La sal aleatoria debe generar hashes distintos para la misma clave"
    );
    assert!(verificar_password(password, &hash1));
    assert!(verificar_password(password, &hash2));
}

#[test]
fn test_jwt_generacion_y_validacion_exitosa() {
    let secret = "secreto_de_prueba_laboratorio_123456";
    let user_id = "550e8400-e29b-41d4-a716-446655440000";
    let username = "stefano.casale";

    let (token, fecha_expiracion) =
        generar_token(user_id, username, secret, 60).expect("Fallo al emitir token");

    assert!(!token.is_empty());
    assert!(!fecha_expiracion.is_empty());

    // Validar token y verificar claims
    let claims = validar_token(&token, secret).expect("Token legítimo debe ser válido");
    assert_eq!(claims.sub, user_id);
    assert_eq!(claims.username, username);
    assert!(claims.exp > claims.iat);
}

#[test]
fn test_jwt_rechazo_firma_alterada_y_secreto_incorrecto() {
    let secret_correcto = "secreto_original_correcto";
    let secret_atacante = "secreto_atacante_falso";
    let user_id = "user-123";
    let username = "atacante";

    let (token, _) =
        generar_token(user_id, username, secret_correcto, 60).expect("Fallo al emitir token");

    // Rechazar si se valida con un secreto diferente
    assert!(
        validar_token(&token, secret_atacante).is_err(),
        "Debe rechazar token firmado con otra clave"
    );

    // Rechazar si se altera la firma del token
    let token_alterado = format!("{}extra", token);
    assert!(
        validar_token(&token_alterado, secret_correcto).is_err(),
        "Debe rechazar token con firma adulterada"
    );
}

#[test]
fn test_jwt_rechazo_token_expirado() {
    let secret = "secreto_demo_expiracion";
    let user_id = "user-expirado";
    let username = "usuario.demo";

    // Generar un token con vigencia negativa (-1 minuto) para simular vencimiento
    let (token_vencido, _) =
        generar_token(user_id, username, secret, -1).expect("Fallo al emitir token");

    let resultado = validar_token(&token_vencido, secret);
    assert!(
        resultado.is_err(),
        "El validador de JWT debe rechazar tokens cuya fecha de expiración haya pasado"
    );
}

#[test]
fn test_sqlite_usuarios_crud_unicidad_e_invariante_inv16() {
    // Usar base de datos en memoria para pruebas rápidas aisladas
    let pool = inicializar_db(":memory:").expect("Error al inicializar SQLite en memoria");

    let usuario1 = UsuarioDb {
        id: "usr-001".to_string(),
        username: "stefano.c".to_string(),
        nombre_visible: "Stefano Casale".to_string(),
        correo_normalizado: "stefano@usb.ve".to_string(),
        correo_original: "Stefano@USB.ve".to_string(),
        password_hash: hashear_password("ClaveSecreta10!").unwrap(),
        creado_en: "2026-11-05T19:00:00Z".to_string(),
    };

    // 1. Inserción exitosa
    insertar_usuario(&pool, &usuario1).expect("Inserción de usuario debe ser exitosa");

    // 2. Búsqueda por username, correo e id
    let encontrado_username = buscar_por_username(&pool, "stefano.c")
        .expect("Consulta por username")
        .expect("Usuario debe existir");
    assert_eq!(encontrado_username.id, "usr-001");
    assert_eq!(encontrado_username.nombre_visible, "Stefano Casale");

    let encontrado_correo = buscar_por_correo(&pool, "stefano@usb.ve")
        .expect("Consulta por correo")
        .expect("Usuario debe existir");
    assert_eq!(encontrado_correo.username, "stefano.c");

    let encontrado_id = buscar_por_id(&pool, "usr-001")
        .expect("Consulta por id")
        .expect("Usuario debe existir");
    assert_eq!(encontrado_id.correo_original, "Stefano@USB.ve");

    // 3. Unicidad de username: rechazo de duplicado
    let duplicado_username = UsuarioDb {
        id: "usr-002".to_string(),
        username: "stefano.c".to_string(), // Mismo username
        nombre_visible: "Otro Stefano".to_string(),
        correo_normalizado: "otro@usb.ve".to_string(),
        correo_original: "otro@usb.ve".to_string(),
        password_hash: hashear_password("OtraClave10!").unwrap(),
        creado_en: "2026-11-05T19:01:00Z".to_string(),
    };
    assert!(
        insertar_usuario(&pool, &duplicado_username).is_err(),
        "Debe rechazar inserción con nombre de usuario duplicado"
    );

    // 4. Unicidad de correo normalizado: rechazo de duplicado case-insensitive
    let duplicado_correo = UsuarioDb {
        id: "usr-003".to_string(),
        username: "stefano.nuevo".to_string(),
        nombre_visible: "Nuevo Stefano".to_string(),
        correo_normalizado: "stefano@usb.ve".to_string(), // Mismo correo normalizado
        correo_original: "STEFANO@usb.ve".to_string(),
        password_hash: hashear_password("OtraClave10!").unwrap(),
        creado_en: "2026-11-05T19:02:00Z".to_string(),
    };
    assert!(
        insertar_usuario(&pool, &duplicado_correo).is_err(),
        "Debe rechazar inserción con correo duplicado"
    );

    // 5. Verificación de Invariante INV-16 / RES-02:
    // El servidor nunca tiene tablas de cuentas, saldos, movimientos ni tasas personales
    let conn = pool.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type='table';")
        .unwrap();
    let tablas: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(|r| r.unwrap())
        .collect();

    for tabla_prohibida in &["cuentas", "movimientos", "tasas", "saldos", "categorias"] {
        assert!(
            !tablas.contains(&tabla_prohibida.to_string()),
            "Invariante INV-16 violado: la base de datos del servidor contiene la tabla prohibida '{}'",
            tabla_prohibida
        );
    }
}
