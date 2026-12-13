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
