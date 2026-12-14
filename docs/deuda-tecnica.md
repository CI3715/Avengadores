# Registro de Deuda Técnica — Cuentas Claras

## D-001 — Fallback en texto plano para token de sesión sin keyring del SO

- estado: resuelta

- **Problema original:** Cuando el llavero del sistema operativo no estaba disponible, el JWT se guardaba en texto plano en .token_sesion_fallback.

- **Solución implementada:** El fallback cifra el token con XChaCha20Poly1305 y genera un nonce aleatorio de 24 bytes en cada escritura. La cabecera de formato se autentica junto con el contenido. El llavero del SO sigue siendo la primera opción.

- **Clave local:** Se deriva con SHA-256 a partir de CARGO_PKG_NAME, un separador fijo y una semilla aleatoria local de 32 bytes. La semilla persiste en un archivo separado dentro del directorio de datos de la aplicación. En Unix, los archivos nuevos se crean con permisos 0600; en Windows heredan los permisos del directorio.

- **Lectura segura:** Los datos manipulados, truncados, las claves inválidas y los archivos antiguos en texto plano se tratan como sesión inexistente, sin panic. Las sesiones antiguas del fallback requieren iniciar sesión nuevamente.

- **Cierre de sesión:** El borrado local elimina tanto el token cifrado como su semilla. Los errores de eliminación local se devuelven al llamador.

- **Alcance de protección:** Evita almacenar el JWT en claro y permite detectar alteraciones. El acceso conjunto al token cifrado y a su semilla permite descifrarlo; el fallback depende también de los permisos del perfil local.

- **Archivos:** tauri-app/src-tauri/src/sesion/keyring_almacen.rs, cifrado_fallback.rs, almacen_fallback.rs y soporte_seguridad_pi.rs.

- **Pruebas realizadas:** Cifrado y recuperación, nonce distinto por escritura, rechazo de clave incorrecta, manipulación y truncamiento; verificación del archivo en disco sin JWT en claro y eliminación de token y semilla.

- **Co-creación:** Función derivar_clave_fallback cocreada con pi, revisada e integrada con pruebas unitarias.


## D-002 bug visual de advertencia de prueba de indempotencia

- **Que y donde:** aparece un bug visual al momento de darle a prueba de indempotencia desde el cursor 0 donde aparece un aviso de que no se pudo, pero realmente si se pudo, solo que con un pequeo retraso, y el aviso no se va a menos que salgas de la pantalla. En tauri-app/src/pantallas/sincronizacion/
- **Por que se acepto:** como no se rompe nada realmente, se decidio aceptar el uso provisional para deshacerse del bug y no dedicar recursos a ese apartado sin necesidad
- **Impacto si no se paga:** el usuario podria ver ese aviso y pensar que algo salio mal, cuando no fue asi
- **Como resolverla:** buscar en tauri-app/src/pantallas/sincronizacion la causa del delay o simplemente forzar al aviso a permanecer solopor unos instantes. Estimacion 4-8 horas
- **Condicion de disparo:** darle al boton prueba de indempotencia en sincronizacion



## D-003 — Lógica monetaria, redundancias y asimetría de contratos en frontend
- **Que y donde:** Reglas monetarias, formateo o validaciones en TypeScript (`compararMontos.ts`, `FormularioMovimiento.tsx`, `presentacionPresupuesto.ts`, `InsigniaVariacion.tsx`, `FormularioExportacion.tsx`, `FormularioDestinoSincronizacion.tsx`, `lib.rs`), llamadas redundantes a `useCuentas()` y `useTasas()` en `PatrimonioPantalla.tsx` (`patrimonio.ts`, `consultar_patrimonio.rs`), y DTOs/argumentos mezclando `camelCase` y `snake_case` (`sugerir_categoria.rs`, `lib.rs`, `sugerenciasTipos.ts`, `categorias.ts`, `gruposServicio.ts`).
- **Por que se acepto:** Permitió avanzar rápido en entregas previas y conectar pantallas nuevas sin esperar cambios previos en todos los contratos IPC o vistas.
- **Impacto si no se paga:** Afecta al equipo frontend y a la integridad del núcleo en `tauri-app/src/` y `src-tauri/src/` ante desvíos en reglas monetarias, recargas innecesarias en `PatrimonioPantalla` o inconsistencias al mantener y extender comandos IPC.
- **Como resolverla:** Exponer campos `*_formateado` desde Rust en presupuestos e informes, mover la alerta de saldo negativo al núcleo, unificar validación con `.trim()` al exportar e importar, quitar `useCuentas()` y `useTasas()` redundantes en `PatrimonioPantalla` y normalizar convenciones `camelCase`/`snake_case` en DTOs y servicios — estimacion: 6 h
- **Condicion de disparo:** Durante el cierre de entregas o al modificar pantallas de patrimonio, presupuestos, movimientos, respaldo o sugerencias.

## D-004 — Sobrecarga de opciones de año, race conditions en hooks y fallos de formulario
- **Que y donde:** Selector de años que genera ~2.026 `<option>` en `PresupuestosPantalla.tsx`, falta de control de peticiones obsoletas o duplicación de recarga en `useGrupo.ts`, `useAmistades`, `useGrupos`, `useBandejaSincronizacion` y `useCuentaDelGrupo`, envío sin monedas cargadas en `FormularioGrupo.tsx`, y manejo de fechas o sugerencias al borrar nota.
- **Por que se acepto:** Se priorizó tener el flujo funcional en pantalla en entregas anteriores sin añadir cancelación de consultas en todos los hooks ni acotar el rango de años en la vista.
- **Impacto si no se paga:** Le duele a los usuarios finales y al equipo frontend en `tauri-app/src/` al renderizar nodos innecesarios en presupuestos, sobrescribir estados en redes lentas o permitir envíos/filtros inconsistentes en grupos e informes.
- **Como resolverla:** Limitar el selector de años al rango real con registros, incorporar control de cancelación o `useUltimaConsulta` en hooks compartidos, bloquear el envío de `FormularioGrupo` mientras cargan las monedas y usar `fecha_contable` en los filtros de informes — estimacion: 5 h
- **Condicion de disparo:** Al estabilizar la UX y rendimiento de `tauri-app/src/` en pruebas con redes lentas o grandes volúmenes de datos.

## D-005 — Código muerto/duplicado, pantalla huérfana, CORS abierto y lockfile extra (estado: resuelta)
- **Que y donde:** Parámetros sin usar en `aplicar_cuota_de_grupo.rs`, pruebas o argumentos fijos en `despachador.rs` y `git.rs`, `EstadoServidorPantalla` comentada en `SideBar.tsx`, `CorsLayer::permissive()` en `server_cc/src/lib.rs`, helpers sin uso en `server_cc/src/db.rs` y `validaciones_grupos.rs`, y `server_cc/Cargo.lock` con `.gitignore` incompleto en `server_cc/`.
- **Por que se acepto:** Se dejaron helpers, pruebas rápidas, rutas comentadas y configuraciones permisivas durante el desarrollo iterativo para no bloquear pruebas locales ni integraciones entre módulos.
- **Impacto si no se paga:** Afectaba a todo el equipo (`M1+M3+M4+M5`) por mayor ruido de mantenimiento, señales engañosas en pruebas, exposición permisiva de CORS en el servidor y duplicación de lockfiles.
- **Como resolverla:** Resuelta en el cierre final: se retiró `EstadoServidorPantalla` y su código asociado de la interfaz por no aportar valor al usuario final, se restringió `CorsLayer` a orígenes explícitos, se eliminaron funciones muertas y parámetros sin uso en `aplicar_cuota_de_grupo.rs`/`server_cc`, se corrigió `git.rs`/`despachador.rs` y se retiró `server_cc/Cargo.lock` usando el `Cargo.lock` del workspace — estimacion: 4 h (completada)
- **Condicion de disparo:** Cerrada antes de la entrega final.

## D-006 — Lecturas repetidas en patrimonio, cobertura parcial de eventos y filtro por prefijos
- **Que y donde:** Cinco lecturas de `listar_eventos()` por consulta en `consultar_patrimonio.rs` y `repositorio.rs`, cobertura de 4 de 14 variantes de `EventoLibro` en `sqlite_eventos_test.rs`, y filtrado de errores por prefijos de texto en `invocar.ts`.
- **Por que se acepto:** Se construyó la proyección de patrimonio por etapas y un filtro defensivo en `invocar.ts` mientras se completaban los casos de eventos y errores tipados en el backend.
- **Impacto si no se paga:** Impacta en el rendimiento de consulta de patrimonio (`M1`/`M2`), deja huecos en las pruebas de persistencia SQLite de eventos y expone a `tauri-app/src/servicios/invocar.ts` a filtrar errores técnicos mediante cadenas literales.
- **Como resolverla:** Reutilizar una sola lectura de eventos en `ConsultarPatrimonioUseCase`, ampliar `sqlite_eventos_test.rs` a las 14 variantes de `EventoLibro` y asegurar que los comandos Tauri devuelvan `ErrorValidacionDto` tipado sin depender de prefijos en `invocar.ts` — estimacion: 4 h
- **Condicion de disparo:** Cuando se optimice el rendimiento de consultas o se amplíe la suite de pruebas de infraestructura y IPC.

## D-007 — Cálculo de vista previa y reglas de división duplicado entre `vista_grupos.rs` y `server_cc/src/division.rs`
- **Que y donde:** Las validaciones y el reparto de gastos compartidos (`previsualizar_division_con_precision`) viven duplicados en `tauri-app/src-tauri/src/vista_grupos.rs` y en `server_cc/src/division.rs`.
- **Por que se acepto:** Se priorizó alinear simétricamente ambas implementaciones (`decimales: 2..=8`, `.normalize().scale()`, unicidad de participantes y aritmética `checked_*`) sin introducir todavía un nuevo crate compartido en el workspace antes del cierre.
- **Impacto si no se paga:** Afecta al equipo backend (`M3`/`M5`) ante el riesgo de divergencia futura entre la vista previa/cola offline de Tauri y la validación autoritativa de `server_cc` si cambian las reglas de división.
- **Como resolverla:** Extraer las funciones puras de validación y reparto de gastos compartidos a un crate común del workspace reutilizado por `server_cc` y `tauri-app/src-tauri` — estimacion: 3 h
- **Condicion de disparo:** Antes de agregar nuevas reglas de división o cambiar la lógica de reparto de gastos compartidos.

## D-008 — Firma de instaladores Android (`.apk`) dependiente de secretos externos en GitHub Actions
- **Que y donde:** La firma de distribución del `.apk` en `.github/workflows/release.yml` (`android-apk`) y `tauri-app/src-tauri/gen/android/app/build.gradle.kts` requiere los cuatro secretos externos `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` y `ANDROID_KEY_PASSWORD` descritos en `docs/adr/ADR-021-inclusion-instalador-android.md`.
- **Por que se acepto:** Por seguridad (`RES-07`) el repositorio no debe almacenar ningún `.keystore` ni sus contraseñas, delegando la firma a secretos configurados en el entorno de GitHub Actions.
- **Impacto si no se paga:** Afecta al proceso de publicación móvil (`M4`/`M5`): si faltan los secretos en el repositorio de GitHub, el job `android-apk` falla explícitamente al ejecutar un tag `v*` en lugar de emitir un `.apk` sin firmar.
- **Como resolverla:** Generar o rotar un keystore de producción bajo custodia del equipo y registrar los cuatro secretos en Settings -> Secrets and variables -> Actions de GitHub — estimacion: 1 h
- **Condicion de disparo:** Al configurar por primera vez o rotar los certificados de firma antes de publicar un tag `v*`.

## D-009 — Claves de idempotencia sin caducidad ni poda automática en `server_cc` (`MI-02`)
- **Que y donde:** La tabla `idempotencia_claves` en `server_cc/src/db.rs` y `server_cc/src/db/migraciones.rs` conserva indefinidamente todas las respuestas cacheadas por `(clave, usuario_id, ruta)`, sin TTL ni limpieza periódica (documentado en `docs/c4/README.md`).
- **Por que se acepto:** Todavía no existe un plazo máximo definido para reintentos de la cola offline en dispositivos desconectados, por lo que purgar claves arbitrariamente podría causar duplicación si un dispositivo reconecta semanas después.
- **Impacto si no se paga:** Afecta al almacenamiento y mantenimiento de `server_cc` (`M5`) porque `idempotencia_claves` crece de forma monótona conforme se registran gastos compartidos.
- **Como resolverla:** Definir un TTL oficial de cola offline (por ejemplo 30 días), añadir expiración en `cola_gastos_offline` y ejecutar una poda periódica (`DELETE FROM idempotencia_claves WHERE creado_en < ...`) al arrancar o en tarea programada de `server_cc` — estimacion: 2 h
- **Condicion de disparo:** Cuando la aplicación pase a operar con volumen sostenido en producción o se fije una ventana máxima oficial de retención offline.
