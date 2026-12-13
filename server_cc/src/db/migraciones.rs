use rusqlite::{params, Connection, OptionalExtension, Result, TransactionBehavior};

const ESQUEMA_INICIAL: &str = r#"
CREATE TABLE IF NOT EXISTS usuarios (
             id TEXT PRIMARY KEY,
             username TEXT NOT NULL UNIQUE,
             nombre_visible TEXT NOT NULL,
             correo_normalizado TEXT NOT NULL UNIQUE,
             correo_original TEXT NOT NULL,
             password_hash TEXT NOT NULL,
             creado_en TEXT NOT NULL
         );

         CREATE TABLE IF NOT EXISTS amistades (
             id TEXT PRIMARY KEY,
             usuario_emisor_id TEXT NOT NULL REFERENCES usuarios(id),
             usuario_receptor_id TEXT NOT NULL REFERENCES usuarios(id),
             estado TEXT NOT NULL CHECK(estado IN ('PENDIENTE', 'ACEPTADA', 'RECHAZADA')),
             creado_en TEXT NOT NULL,
             respondido_en TEXT
         );

         CREATE TABLE IF NOT EXISTS grupos (
             id TEXT PRIMARY KEY,
             nombre TEXT NOT NULL,
             descripcion TEXT,
             moneda TEXT NOT NULL,
             actividad TEXT,
             creado_por TEXT NOT NULL REFERENCES usuarios(id),
             creado_en TEXT NOT NULL
         );

         CREATE TABLE IF NOT EXISTS grupo_miembros (
             id TEXT PRIMARY KEY,
             grupo_id TEXT NOT NULL REFERENCES grupos(id),
             usuario_id TEXT NOT NULL REFERENCES usuarios(id),
             rol TEXT NOT NULL CHECK(rol IN ('ADMIN', 'MIEMBRO')),
             estado TEXT NOT NULL CHECK(estado IN ('PENDIENTE', 'ACEPTADO', 'RECHAZADO')),
             creado_en TEXT NOT NULL,
             respondido_en TEXT,
             UNIQUE(grupo_id, usuario_id)
         );

         CREATE TABLE IF NOT EXISTS grupo_gastos (
             id TEXT PRIMARY KEY,
             grupo_id TEXT NOT NULL REFERENCES grupos(id),
             concepto TEXT NOT NULL,
             monto TEXT NOT NULL,
             fecha TEXT NOT NULL,
             pagado_por TEXT NOT NULL REFERENCES usuarios(id),
             regla TEXT NOT NULL,
             creado_en TEXT NOT NULL
         );

         CREATE TABLE IF NOT EXISTS grupo_gasto_divisiones (
             id TEXT PRIMARY KEY,
             gasto_id TEXT NOT NULL REFERENCES grupo_gastos(id),
             usuario_id TEXT NOT NULL REFERENCES usuarios(id),
             monto_cuota TEXT NOT NULL,
             porcentaje TEXT,
             incluye_redondeo INTEGER NOT NULL DEFAULT 0,
             UNIQUE(gasto_id, usuario_id)
         );

         CREATE TABLE IF NOT EXISTS usuario_cambios (
             id TEXT PRIMARY KEY,
             usuario_id TEXT NOT NULL REFERENCES usuarios(id),
             posicion INTEGER NOT NULL,
             grupo_id TEXT NOT NULL REFERENCES grupos(id),
             gasto_id TEXT NOT NULL REFERENCES grupo_gastos(id),
             concepto TEXT NOT NULL,
             monto_cuota TEXT NOT NULL,
             moneda TEXT NOT NULL,
             fecha TEXT NOT NULL,
             incluye_redondeo INTEGER NOT NULL DEFAULT 0,
             creado_en TEXT NOT NULL,
             UNIQUE(usuario_id, posicion)
         );

         CREATE INDEX IF NOT EXISTS idx_usuario_cambios_cursor
         ON usuario_cambios(usuario_id, posicion);

         CREATE TABLE IF NOT EXISTS idempotencia_claves (
             clave TEXT NOT NULL,
             usuario_id TEXT NOT NULL REFERENCES usuarios(id),
             ruta TEXT NOT NULL,
             request_hash TEXT NOT NULL,
             response_status INTEGER NOT NULL,
             response_body TEXT NOT NULL,
             creado_en TEXT NOT NULL,
             PRIMARY KEY(clave, usuario_id)
         );
"#;

const IDEMPOTENCIA_POR_RUTA: &str = "
CREATE TABLE idempotencia_claves_v2 (
    clave TEXT NOT NULL,
    usuario_id TEXT NOT NULL REFERENCES usuarios(id),
    ruta TEXT NOT NULL,
    request_hash TEXT NOT NULL,
    response_status INTEGER NOT NULL,
    response_body TEXT NOT NULL,
    creado_en TEXT NOT NULL,
    PRIMARY KEY(clave, usuario_id, ruta)
);

INSERT INTO idempotencia_claves_v2
    (clave, usuario_id, ruta, request_hash,
     response_status, response_body, creado_en)
SELECT clave, usuario_id, ruta, request_hash,
       response_status, response_body, creado_en
FROM idempotencia_claves;

DROP TABLE idempotencia_claves;
ALTER TABLE idempotencia_claves_v2 RENAME TO idempotencia_claves;
";

const PRECISION_GRUPOS: &str = "
ALTER TABLE grupos
ADD COLUMN decimales INTEGER NOT NULL DEFAULT 2
CHECK(decimales BETWEEN 2 AND 8);
";

const AMISTADES_UNICAS: &str = "
CREATE UNIQUE INDEX idx_amistades_pareja_activa
ON amistades (
    MIN(usuario_emisor_id, usuario_receptor_id),
    MAX(usuario_emisor_id, usuario_receptor_id)
)
WHERE estado IN ('PENDIENTE', 'ACEPTADA');
";

const INDICES_CONSULTAS: &str = "
CREATE UNIQUE INDEX idx_usuarios_username_nocase ON usuarios(username COLLATE NOCASE);
CREATE INDEX idx_grupo_gastos_grupo_fecha ON grupo_gastos(grupo_id, fecha DESC, creado_en DESC);
CREATE INDEX idx_grupo_miembros_usuario_estado ON grupo_miembros(usuario_id, estado, grupo_id);
CREATE INDEX idx_amistades_receptor_estado ON amistades(usuario_receptor_id, estado);
CREATE INDEX idx_amistades_emisor_estado ON amistades(usuario_emisor_id, estado);
";

pub(super) fn aplicar(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            nombre TEXT NOT NULL,
            aplicado_en TEXT NOT NULL
                DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
        );",
    )?;

    for (version, nombre, sql) in [
        (1_i64, "esquema_inicial", ESQUEMA_INICIAL),
        (2_i64, "idempotencia_por_ruta", IDEMPOTENCIA_POR_RUTA),
        (3_i64, "precision_grupos", PRECISION_GRUPOS),
        (4_i64, "amistades_unicas", AMISTADES_UNICAS),
        (5_i64, "indices_consultas", INDICES_CONSULTAS),
    ] {
        let aplicada = tx
            .query_row(
                "SELECT version FROM schema_migrations WHERE version = ?1",
                params![version],
                |fila| fila.get::<_, i64>(0),
            )
            .optional()?
            .is_some();

        if !aplicada {
            tx.execute_batch(sql)?;
            tx.execute(
                "INSERT INTO schema_migrations (version, nombre)
                 VALUES (?1, ?2)",
                params![version, nombre],
            )?;
        }
    }

    tx.commit()
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migra_esquema_antiguo_conserva_datos_y_no_repite_migraciones() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        conn.execute_batch(ESQUEMA_INICIAL).unwrap();

        conn.execute(
            "INSERT INTO usuarios
             (id, username, nombre_visible, correo_normalizado,
              correo_original, password_hash, creado_en)
             VALUES ('u-prueba', 'ana', 'Ana', 'ana@example.com',
                     'ana@example.com', 'hash-inventado',
                     '2026-12-13T00:00:00Z')",
            [],
        )
        .unwrap();

        conn.execute(
            "INSERT INTO idempotencia_claves
             (clave, usuario_id, ruta, request_hash,
              response_status, response_body, creado_en)
             VALUES ('clave', 'u-prueba', '/grupos/a/gastos', 'hash',
                     201, '{\"id\":\"gasto-anterior\"}',
                     '2026-12-13T00:00:00Z')",
            [],
        )
        .unwrap();

        aplicar(&mut conn).unwrap();
        aplicar(&mut conn).unwrap();

        let cuerpo: String = conn
            .query_row(
                "SELECT response_body FROM idempotencia_claves
                 WHERE clave = 'clave' AND usuario_id = 'u-prueba'
                   AND ruta = '/grupos/a/gastos'",
                [],
                |fila| fila.get(0),
            )
            .unwrap();
        assert_eq!(cuerpo, r#"{"id":"gasto-anterior"}"#);

        let versiones: i64 = conn
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |fila| {
                fila.get(0)
            })
            .unwrap();
        assert_eq!(versiones, 5);

        // La misma clave y usuario pueden existir en otra ruta.
        conn.execute(
            "INSERT INTO idempotencia_claves
             (clave, usuario_id, ruta, request_hash,
              response_status, response_body, creado_en)
             VALUES ('clave', 'u-prueba', '/grupos/b/gastos', 'hash',
                     201, '{}', '2026-12-13T00:00:00Z')",
            [],
        )
        .unwrap();

        // En la misma ruta, la clave continúa siendo única.
        assert!(conn
            .execute(
                "INSERT INTO idempotencia_claves
             SELECT * FROM idempotencia_claves
             WHERE ruta = '/grupos/a/gastos'",
                [],
            )
            .is_err());

        let errores_fk: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_foreign_key_check",
                [],
                |fila| fila.get(0),
            )
            .unwrap();
        assert_eq!(errores_fk, 0);
    }
}
