# MI-20: contrato HTTP y arquitectura

Se alinean OpenAPI y C4 con las rutas y DTO actuales de `server_cc`:

- Perfil público: `username`, sin correo.
- Invitación de amistad: `usuario_id`; respuesta: `aceptar: bool`.
- Listado de grupos: `grupos` planos e invitaciones con los datos reales.
- Grupos: precisión decimal y cantidades de miembros y gastos.
- Detalle: invitaciones pendientes. Balances: nombre visible.
- Cambios de sincronización: nombre del grupo.
- Códigos `SOLICITUD_INVALIDA` y `ERROR_CALCULO`, permisos 403 y rechazos
  JSON de Axum que aún pueden ser texto plano. No se afirma que todas las
  respuestas del framework utilicen el DTO ApiError.
- Reparto con precisión del grupo y alcance transaccional de idempotencia.
- Límites de entrada de MI-33. La longitud máxima de contraseña se expresa
  en bytes UTF-8 mediante descripción y extensión `x-maxUtf8Bytes`; no se
  confunde con `maxLength`, que cuenta caracteres.

`/ping.version` se obtiene de `CARGO_PKG_VERSION`. OpenAPI publica la versión
0.1.0 del servidor; la versión del instalador de Tauri es independiente.

`docs/c4/README.md` corrige las rutas y la ubicación de los transportes.
La respuesta de gasto no se describe como si incluyera balances.

## Comprobación automática

CI instala las dependencias fijadas en `scripts/requirements-openapi.txt`,
valida OpenAPI 3.0 y ejecuta `scripts/validar_openapi.py`. El script compara
los nombres de campos con los DTO de Rust, los tipos booleanos, las rutas,
referencias internas, la versión y los códigos de error. Estas comprobaciones
no prueban por sí solas todos los comportamientos ni todas las restricciones
semánticas: se complementan con las pruebas HTTP existentes.

El modo `--solo-contrato` ejecuta únicamente las comprobaciones propias;
no sustituye a la validación completa realizada por `openapi-spec-validator`.

Validado en Windows: formato, Clippy sin advertencias, 86 pruebas del servidor y validación completa de OpenAPI con las comprobaciones del contrato. La ejecución remota de CI se comprobará al abrir el pull request.

Este bloque no afirma haber desplegado el servidor ni comprobado persistencia
real en un proveedor. MI-35 y el cierre de despliegue se revisan por separado.
