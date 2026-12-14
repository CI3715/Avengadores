# MI-35: CORS y limpieza

CORS deja de ser permisivo y permite únicamente estos orígenes de aplicación
local y desarrollo:

- http://localhost:1420
- http://127.0.0.1:1420
- tauri://localhost
- http://tauri.localhost
- https://tauri.localhost

Se permiten GET, POST y DELETE con Authorization, Content-Type e
Idempotency-Key. El middleware responde los preflight OPTIONS.
Las llamadas nativas de reqwest sin Origin continúan funcionando.
CORS controla permisos de lectura de navegadores: no reemplaza JWT,
permisos de grupo ni validación de entrada.

Se retiran `formatear_concepto_cambio` y `evaluar_limite_cursor` del servidor,
junto con sus pruebas exclusivas, porque no tienen llamadas de producción.
Se mantienen el hash y la extracción de clave cocreados con pi que sí se usan.
La trazabilidad del código retirado permanece en el historial Git.
El validador de moneda no se elimina: ya es la implementación común del servidor.

La pantalla Estado del servidor y su entrada comentada en la barra lateral se
retiran de la interfaz de usuario para no exponer configuración técnica al
usuario final ni mantener código comentado o pantallas huérfanas. No se agrega
cálculo de negocio a React.

La prueba `test_serializar_payload_offline_error` ahora fuerza un error real
de Serialize y exige Err, en lugar de probar de nuevo un resultado exitoso.

Se incorporan cinco pruebas de CORS: origen permitido, origen ajeno, cliente
sin Origin, preflight y autenticación independiente de CORS.

Pendiente de validar en Windows: formato, Clippy, pruebas Rust y build frontend.
La eliminación de un Cargo.lock redundante dentro de server_cc se comprobará
por separado contra los archivos reales del repositorio; no se borra un archivo
que no vino incluido en la copia revisada.

Este bloque no modifica las firmas del caso de uso AplicarCuotaDeGrupo ni los
contratos del transporte, que requieren el contexto completo de sus crates.
Tampoco atribuye un código HTTP real al ErrorValidacionDto cuando ese DTO
solo aporta campo y mensaje: ese punto de clasificación requiere una revisión
específica del cliente y sus pruebas de transporte.
