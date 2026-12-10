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
