# Corrección de la Entrega 1 — Ping del servidor

## Observación

> servidorServicio.ts y usePing.ts hacen el GET con axios desde el front en vez de invoke('ping_servidor').

La especificación de la Entrega 1 (§§2.2–2.4) pide que la interfaz de escritorio invoque `ping_servidor`, que Rust haga `GET /ping` y que la pantalla muestre el resultado y el tiempo de respuesta. La Guía Técnica establece la dirección de las dependencias y el límite de comunicación con el servidor. La llamada directa desde React dejaba la petición HTTP en la interfaz y usaba una URL fija de localhost que podía diferir de la configuración de las funciones compartidas.

## Cambio implementado

- **Antes:** pantalla React → `usePing(url)` → `servidorServicio.ts` → Axios → `GET /ping`.
- **Ahora:** pantalla React → `usePing()` → `servidorServicio.ts` → `invocar("ping_servidor")` → comando Tauri → `ClienteServidor::ping()` → `GET /ping`.

El comando utiliza el cliente `reqwest` ya creado por Tauri para las operaciones con el servidor. Usa su URL base y su timeout de cinco segundos. El GET se hace sin autenticación ni datos del libro. El [endpoint Axum](../server_cc/src/lib.rs) conserva su contrato de cuatro campos. El acceso a **Estado del servidor** permanece comentado en la barra lateral. Cuando se habilita para una demostración, el botón **Verificar Conexión con el Servidor** limpia el resultado anterior y muestra el nuevo estado, la latencia y el código HTTP cuando lo recibe.

### Archivos modificados

| Área | Archivos |
|---|---|
| Rust y Tauri | [cliente.rs](../tauri-app/src-tauri/src/servicios_remotos/cliente.rs) contiene el método HTTP, el DTO y las pruebas. [lib.rs](../tauri-app/src-tauri/src/lib.rs) contiene el comando y su registro. |
| Interfaz | [servidorServicio.ts](../tauri-app/src/servicios/servidorServicio.ts), [ping.ts](../tauri-app/src/tipos/ping.ts), [usePing.ts](../tauri-app/src/hooks/usePing.ts), [EstadoServidorPantalla.tsx](../tauri-app/src/pantallas/estado-servidor/EstadoServidorPantalla.tsx) y [SideBar.tsx](../tauri-app/src/componentes/layout/SideBar.tsx). |
| Dependencias | [package.json](../tauri-app/package.json) y [package-lock.json](../tauri-app/package-lock.json) retiran Axios y los paquetes que quedaron sin consumidores. Las versiones e integridades de los paquetes conservados coinciden con el lockfile anterior. |
| Documentación | Este documento, [README.md](../README.md) y [THIRD-PARTY-NOTICES](../THIRD-PARTY-NOTICES). |

## Contrato del comando

`invoke("ping_servidor")` se llama sin argumentos. Los resultados del ping tienen las siguientes claves JSON.

| Clave | Valor |
|---|---|
| `datos` | En HTTP 200 con el cuerpo esperado, contiene `estado`, `mensaje`, `version` y `timestamp`, las cuatro cadenas que entregó el servidor. En caso de error, es `null`. |
| `codigo_http` | Código entero de la respuesta recibida. Es `null` si el cliente todavía no había recibido cabeceras HTTP cuando falló el intento. |
| `latencia_ms` | Milisegundos enteros transcurridos, medidos en Rust. Puede ser `0` si el intento dura menos de un milisegundo. |
| `error` | `null` en éxito. En caso de error contiene `tipo`, `campo` (siempre `"servidor"`) y `mensaje`. |

| Tipo de error | Cuándo se devuelve |
|---|---|
| `http` | Llegó una respuesta cuyo código es diferente de 200. Se conserva el código recibido. |
| `timeout` | Se agotó el tiempo de espera al enviar la petición o leer el cuerpo. Se conserva el código si ya habían llegado las cabeceras. |
| `respuesta_invalida` | La respuesta HTTP 200 llegó con un cuerpo que el cliente no pudo leer con la estructura de ping. Se conserva el 200. |
| `conexion` | Falló la comunicación antes de recibir una respuesta, como al comprobar el puerto con el servidor apagado. El código HTTP es `null`. |

`SERVER_URL` se configura en el entorno de Tauri y su valor predeterminado es `http://127.0.0.1:3000`. La misma variable se usa para las funciones compartidas. Si se cambia `SERVER_PORT` al iniciar Axum, la URL de Tauri debe incluir el puerto elegido.

## Pruebas y resultados

Las comprobaciones se ejecutaron en una copia temporal en WSL, con el lockfile fijo, un servidor en loopback y entornos de datos aislados.

| Comprobación | Resultado observado |
|---|---|
| `cargo fmt --all -- --check` | Pasó. |
| `cargo build --locked --offline -p tauri-app -p server_cc` | Compilaron Tauri y Axum. |
| `cargo test --locked --offline -p tauri-app --lib servicios_remotos::cliente::tests -- --test-threads=1` | 12 pasaron, 0 fallaron. Incluye un 503 seguido de un 200 con la misma instancia del cliente y un timeout durante la lectura del cuerpo. |
| `cargo clippy --locked --offline -p tauri-app --all-targets -- -D warnings` | Pasó. |
| `npm run build` en `tauri-app` | Pasó sin Axios. |
| Recorrido en una ventana nativa de Tauri | Con el acceso de demostración habilitado, se verificaron la navegación, el resultado de Axum y la recuperación al reintentar. Un intermediario local permitió producir los fallos de forma controlada. Se registraron cinco peticiones al endpoint, todas sin autenticación. Se observaron cero intentos de `GET /ping` directo desde el webview. |

| Caso del recorrido nativo | Resultado visible |
|---|---|
| Respuesta real de Axum | Conectado, HTTP 200, mensaje «Servidor Cuentas Claras activo», versión `0.2.0` y latencia de 202 ms en ese intento. |
| Error HTTP simulado | Estado Error con HTTP 503 y sin los datos del intento anterior. |
| Cuerpo inválido simulado | Estado Error con el HTTP 200 recibido y el mensaje de respuesta inválida. |
| Timeout antes de las cabeceras | Estado Error, latencia de 5002 ms en ese intento y sin código HTTP. |
| Puerto sin servidor | Estado Error con aviso de conexión y sin código HTTP. |
| Reintento tras restablecer el servicio | Conectado, HTTP 200 y latencia de 15 ms en ese intento. El error anterior dejó de mostrarse. |

La prueba de sistema se ejecutó con el binario de desarrollo en WSLg. Queda pendiente repetir el recorrido si se publica un instalador para otra plataforma.

## Demostración local

Usa dos terminales en Bash (Linux o WSL con WSLg), desde la raíz del repositorio. Ten disponibles las dependencias y los [prerrequisitos de Tauri](manual-instalacion.md#2-despliegue-local-para-pruebas--desarrollo). El puerto 3900 es de ejemplo y debe estar libre. Usa únicamente los datos y la clave ficticios del ejemplo.

En una copia local de prueba, quita temporalmente el comentario del botón **Estado del servidor** en [SideBar.tsx](../tauri-app/src/componentes/layout/SideBar.tsx) para poder abrir la pantalla.

**Terminal 1.** Inicia el servidor con una base de datos temporal.

```bash
PING_SERVER_DIR="$(mktemp -d)"
SERVER_HOST=127.0.0.1 SERVER_PORT=3900 \
  DATABASE_URL="$PING_SERVER_DIR/server.db" \
  JWT_SECRET="clave-ficticia-para-demostrar-el-ping-local" \
  cargo run --locked -p server_cc
```

**Terminal 2.** Configura la misma URL al iniciar Tauri, con un directorio de datos aparte y sin acceso al llavero de la sesión habitual.

```bash
PING_APP_DIR="$(mktemp -d)"
cd tauri-app
SERVER_URL=http://127.0.0.1:3900 \
  XDG_DATA_HOME="$PING_APP_DIR/datos" \
  APPDATA="$PING_APP_DIR/appdata" \
  DBUS_SESSION_BUS_ADDRESS="unix:path=$PING_APP_DIR/sin-dbus" \
  npm run tauri dev
```

1. Abre **Estado del servidor** en la barra lateral y pulsa **Verificar Conexión con el Servidor**. Comprueba el estado **Conectado**, el HTTP 200, el mensaje, la versión y la latencia.
2. Detén Axum con `Ctrl+C` en la primera terminal y pulsa de nuevo el botón. Comprueba el mensaje de conexión y que ya no aparece el HTTP 200 del intento previo.
3. Reinicia Axum con el mismo comando y vuelve a pulsar el botón. Comprueba que reaparecen los datos del servidor y desaparece el error, con la ventana de Tauri abierta.
