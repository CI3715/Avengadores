# Correcciones del backend: idempotencia y migraciones

## ME-01: registro atómico de gastos

La comprobación de la clave de idempotencia y el guardado del gasto,
sus divisiones, los cambios de los participantes y la respuesta se
realizan dentro de una misma transacción SQLite BEGIN IMMEDIATE.

Si falla cualquiera de las escrituras, se revierte la operación.
La primera solicitud devuelve 201; un reintento idéntico devuelve
200 con el mismo gasto. Reutilizar la clave en la misma ruta y con
otro contenido devuelve 409.

## MI-02: aislamiento de claves

La clave se identifica mediante (clave, usuario_id, ruta).
Así, dos grupos pueden recibir la misma clave sin compartir respuestas.

### Política de conservación y expiración

Las claves no caducan ni se eliminan automáticamente.
No existe todavía un plazo máximo de reenvío para la cola offline;
eliminar una clave permitiría que un reintento antiguo creara otro gasto.

Esta decisión implica crecimiento del almacenamiento de claves y
respuestas. Una futura limpieza deberá definir primero el plazo de
reintentos admitido y cómo rechazar solicitudes vencidas, o conservar
un registro duradero que impida volver a crear el gasto.

La protección depende de conservar la base de datos del servidor.
Las migraciones no resuelven la pérdida de datos de un disco efímero.

## ME-04: migraciones versionadas

La tabla schema_migrations registra las versiones aplicadas.
La versión 1 establece el esquema inicial y la versión 2 cambia la
clave primaria de idempotencia para incluir la ruta.

Las migraciones se ejecutan al iniciar, dentro de una transacción.
La actualización conserva los registros existentes y no repite las
versiones ya aplicadas. Se configura una espera SQLite de 5 segundos
ante bloqueos.

Este cambio cubre las migraciones. La persistencia del despliegue y
la configuración de la URL del servidor deben revisarse por separado.

## Pruebas incorporadas

- Solicitudes concurrentes en base de datos y mediante la API.
- Reversión de gasto, divisiones y cambios si falla la clave.
- Misma clave en dos grupos con resultados independientes.
- Migración desde el esquema antiguo conservando los registros.
- Reejecución de migraciones sin duplicarlas.

## ME-03 y MI-08: monedas y precisión

El servidor acepta códigos de 3 a 5 letras, normalizados a mayúsculas,
de acuerdo con la regla del dominio. USDT ya no se rechaza por tener
cuatro letras. Los dos validadores del servidor utilizan una sola regla.

La migración 3 añade decimales al grupo, con rango de 2 a 8.
Los grupos existentes conservan 2. La creación admite un campo opcional
decimales y las respuestas de creación, listado y detalle lo incluyen.

El cliente obtiene la precisión del catálogo y la envía al crear el grupo.
Actualmente VES, USD, EUR y USDT tienen 2 decimales en el dominio.
Las monedas personalizadas de 0 o 1 decimal no están cubiertas por
el rango de grupos de esta corrección.

El reparto usa la precisión guardada en el grupo, tanto para truncar
las cuotas como para distribuir la unidad mínima sobrante.
Las funciones anteriores del motor conservan su comportamiento
de 2 decimales.

La escala se comprueba después de normalize(), para aceptar valores
equivalentes como 10.0000 y 10. Las sumas de porcentajes y montos fijos,
y la multiplicación del reparto por porcentajes, comprueban desbordamientos.

La vista previa recibe la precisión del grupo y rechaza participantes
duplicados. El detalle muestra montos, cuotas y balances con esa precisión.

### Validación y cola offline

El registro normal y el registro offline utilizan una validación común
de concepto, monto, fecha, pagador, participantes y regla de reparto.
El servidor conserva sus propias comprobaciones de permisos y miembros.

La cola guarda el nombre, moneda y precisión obtenidos del grupo.
Si no hay información local suficiente para el registro offline,
se devuelve un error en lugar de asumir USD.

Si falla el envío normal, se conserva la misma clave de idempotencia
en la cola. Los errores de guardado local se propagan.
La interfaz comprueba la cola y no realiza un segundo encolado automático.

La asociación de cuentas exige conocer la moneda del grupo y comprobar
su compatibilidad antes de guardar el vínculo.

Los listados de pendientes ya no convierten montos mediante as_f64().
Reutilizan el formato decimal con separadores de miles. Los registros
antiguos sin moneda muestran "Moneda desconocida"; un monto ilegible
se muestra como inválido, en lugar de convertirse silenciosamente en cero.

### Validación realizada

- Pruebas del motor con las tres reglas y hasta 8 decimales.
- Prueba HTTP de grupo USDT con precisión explícita de 8 decimales.
- Comprobación de cuotas, balances y cambios de sincronización.
- Pruebas de duplicados, ceros sobrantes y desbordamientos.
- Pruebas de formato de pendientes y compatibilidad con registros antiguos.
- cargo test --workspace: 333 pruebas aprobadas.
- cargo clippy --workspace --all-targets -- -D warnings: aprobado.
- Compilación de TypeScript y Vite: aprobada.
