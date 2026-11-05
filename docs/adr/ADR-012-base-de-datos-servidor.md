# ADR-005: Selección del Motor de Base de Datos para el Servidor Central (server_cc)

* **Estado:** Aceptada
* **Fecha:** 2026-11-05
* **Decisor:** Stefano Casale Pérez (Líder Técnico Backend)
* **Requerimientos asociados:** RF-SOC-01, RF-SOC-02, RF-SOC-03, RNF-05, RES-02, RES-04, INV-16.

---

## 1. Contexto

A partir de la Entrega 5, el sistema *Cuentas Claras* incorpora funcionalidad de identidad social y autenticación en el servidor central (`server_cc`), permitiendo el registro de usuarios, inicio de sesión seguro y emisión de tokens temporales de acceso (JWT).

El diseño de la persistencia del servidor está sujeto a restricciones fundamentales del proyecto:
1. **Restricción Inviolable de Privacidad (INV-16 / RES-02):** El servidor central tiene terminantemente prohibido almacenar cuentas, movimientos, saldos, categorías o tasas personales. Su único alcance es la identidad social (usuarios, credenciales seguras y, en futuras entregas, amistades y solicitudes grupales).
2. **Despliegue y Recursos (RES-04):** El servidor debe poder operar dentro del nivel gratuito de un proveedor de nube o ejecutarse en entornos de laboratorio universitario con arranque en frío (*cold start*) mínimo y sin fricción de configuración.
3. **Reproducibilidad de Pruebas:** Los evaluadores y miembros del equipo deben poder compilar y ejecutar la suite completa de pruebas (`cargo test --workspace`) en cualquier máquina sin necesidad de configurar servicios externos pesados (como instancias de PostgreSQL en Docker o bases de datos remotas).

---

## 2. Opciones Consideradas

### Opción 1: PostgreSQL / MySQL externo (vía SQLx o Diesel)
* **Ventajas:** Motor relacional cliente-servidor tradicional para entornos de producción concurrentes a gran escala.
* **Desventajas:** 
  * Requiere infraestructura externa activa (Docker, demonio de PostgreSQL instalado o conexión a BD en la nube).
  * Si la base de datos no está levantada en la máquina de corrección, los tests automatizados fallan de inmediato.
  * Consumo elevado de memoria y tiempo de arranque incompatible con el espíritu ágil y portable del laboratorio.

### Opción 2: SQLite Embebido Independiente (vía `rusqlite` con feature `bundled`)
* **Ventajas:**
  * **Cero dependencias externas:** El motor SQLite se compila estáticamente dentro del binario del servidor.
  * **Portabilidad absoluta:** Funciona idénticamente en Linux, macOS y Windows sin instalar ningún servicio previo.
  * **Cold Start Instantáneo (< 5 ms):** Cumple a cabalidad con la restricción `RES-04`.
  * **Aislamiento Físico y Lógico (INV-16):** El archivo `server_cc.db` es completamente independiente de la base de datos del libro personal de Tauri (`app_data_dir/cuentas_claras.db`), garantizando que jamás se mezclen datos de identidad con libros locales.
  * **Transaccionalidad ACID y Modo WAL:** Ofrece concurrencia adecuada y consistencia estricta para operaciones de registro e inicio de sesión.
* **Desventajas:**
  * Escrituras concurrentes serializadas a nivel de archivo (mitigado con PRAGMA WAL y suficiente para la escala requerida).

---

## 3. Decisión

Se adopta **SQLite Embebido Independiente** como motor de persistencia del servidor central `server_cc`, utilizando el crate **`rusqlite 0.35`** con la feature `bundled`.

La base de datos se inicializa en el archivo configurado por la variable de entorno `DATABASE_URL` (por defecto `server_cc.db`), aplicando claves foráneas y restricciones `UNIQUE` sobre `username` y `correo_normalizado`.

---

## 4. Consecuencias y Mitigaciones

* **Positivas:**
  * Ejecución inmediata de `cargo test -p server_cc` en cualquier máquina limpia.
  * Cumplimiento estricto de las restricciones RES-02, RES-04 y el invariante INV-16.
  * El servidor sigue siendo liviano, autónomo y rápido.
* **Mitigación de Concurrencia:**
  * Se gestiona el acceso mediante un pool thread-safe (`Arc<Mutex<Connection>>`) compartido en el estado de Axum (`AppState`), garantizando sincronización segura entre hilos de Tokio.
  * Si en una fase posterior el proyecto requiriera migrar a PostgreSQL para despliegue en clúster, la interfaz modular del repositorio en `server_cc/src/db.rs` permitirá sustituir el adaptador sin alterar los controladores ni las reglas de negocio.
