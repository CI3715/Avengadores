# Avengadores
equipo para el lab se software sep-dic 2026

# dependencias:

# Rust
 se necesitan los paquetes "rustc" y "cargo", y es recomendable instalar "rustup", el cual es la herramienta oficial para manejar todo lo que tenga que ver con versiones, descargas, etc de rust
 
# Node.js
para que tauri corra en necesario tener Node.js para usar npm

# Tauri 2
dependiendo del sistema operativo, se va a necesitar algunas cosas mas para usar tauri, en la siguiente url se deja
la guia completa: https://v2.tauri.app/es/start/prerequisites/

# ejecucicon en modo developer:

Para prender el servidor nos colocamos dentro del directorio `server_cc` y ejecutamos `cargo run`.
Esto iniciará el servidor en `http://127.0.0.1:3000`.

En otra terminal, colocarse dentro de `tauri-app` y ejecutar `npm run tauri dev`.

---

## Configuración y Variables de Entorno (`server_cc`)

El servidor central colaborativo (`server_cc`) se configura mediante variables de entorno (soportando archivos `.env` en la raíz de `server_cc/` a través de `dotenvy`). Se incluye una plantilla de referencia en `server_cc/.env.example`.

| Variable | Tipo / Valor por defecto | Descripción |
|---|---|---|
| `SERVER_HOST` | `127.0.0.1` | Dirección IP de enlace de la interfaz de red del servidor Axum. |
| `SERVER_PORT` | `3000` | Puerto TCP en el que el servidor escucha peticiones HTTP. |
| `DATABASE_URL` | `server_cc.db` | Ruta al archivo de base de datos SQLite del servidor (aislado de los libros personales, INV-16). |
| `JWT_SECRET` | **Obligatorio** (sin default) | Secreto criptográfico para firma HMAC-SHA256 de tokens de sesión JWT (RES-07). Debe tener al menos 32 caracteres aleatorios. **El servidor falla de inmediato en el arranque si esta variable no está definida.** |
| `JWT_EXPIRACION_MINUTOS` | `60` | Tiempo de vida de los tokens JWT de sesión en minutos (usar `1` para demostraciones de expiración). |

### Variable de entorno del cliente Tauri (`tauri-app`)

| Variable | Tipo / Valor por defecto | Descripción |
|---|---|---|
| `SERVER_URL` | `http://127.0.0.1:3000` | URL base que el cliente HTTP de Rust comparte entre el ping, la autenticación y las funciones colaborativas. Se define en el entorno del proceso Tauri o al compilar el release. |

Para detalles de la integración interna del comando `ping_servidor` en Rust, consulta la [corrección de la Entrega 1](docs/correccion-entrega-1-ping.md).

---

## Almacenamiento Local y Autonomía Offline (SQLite)
La base de datos local del libro personal no requiere instalar ningún motor externo (RES-05, RNF-12, INV-16, RNF-01). Todos los datos financieros, tasas de cambio personales y configuraciones de moneda residen exclusivamente en SQLite embebido en el dispositivo:
- Linux / WSL: `~/.local/share/com.nando.tauri-app/cuentas_claras.db`
- Windows: `%APPDATA%\com.nando.tauri-app\cuentas_claras.db`

**Privacidad y Autonomía Total (INV-16, RNF-01):** La aplicación de escritorio funciona al 100% de manera autónoma con el servidor central apagado y la conexión a internet deshabilitada. Las tasas de cambio son personales y jamás se transmiten a servidores remotos.

---

## Pruebas Automatizadas (Entrega 4)

La suite de pruebas automatizadas valida la arquitectura hexagonal, invariantes de dominio, casos de uso de aplicación, persistencia Event Sourcing y flujos de consolidación patrimonial multimoneda.

### 1. Pruebas de Dominio (`crates/dominio`)
Valida las invariantes del modelo financiero:
- `monto_decimal_scale_validation`: Precisión decimal exacta sin coma flotante y validación de escala según la moneda (INV-01, INV-03).
- `sumar_distintas_monedas_error`: Prohibición estricta de sumar montos de monedas distintas sin tasa explícita (INV-02).
- `cuenta_moneda_immutable`: Inmutabilidad de la moneda asignada a la cuenta tras su creación (INV-18).
- `test_inv_04_inmutabilidad_movimiento_original`: Inmutabilidad de los movimientos históricos compensados por ajustes delta (INV-04, INV-05).

Ejecución:
```bash
cargo test -p dominio
```

### 2. Pruebas de Aplicación (`crates/aplicacion`)
Valida la orquestación de casos de uso mediante repositorios en memoria (`RepositorioLibro`):
- Catálogo base de monedas de fábrica (`VES`, `USD`, `EUR`, `USDT`) y validación de unicidad de monedas personalizadas (RF-CAM-01).
- Orquestación de cuentas, validaciones de saldo no negativo y cálculo de subtotales por moneda (RF-LIB-01, INV-02).
- Orquestación de movimientos y correcciones delta (RF-LIB-03, RF-LIB-06).
- Caso de uso `ConsultarPatrimonioUseCase`: resolución de tasas directas, tasas inversas (`1 / tasa`) y manejo de tasa faltante (RF-CAM-04, ADR-09).

Ejecución:
```bash
cargo test -p aplicacion
```

### 3. Pruebas de Infraestructura (`crates/infraestructura`)
Valida la persistencia física en SQLite embebido y el cumplimiento de Event Sourcing:
- `test_persistencia_todos_los_tipos_de_eventos`: Serialización y guardado de todos los tipos de eventos en la tabla `eventos_libro`.
- `test_idempotencia_inv_13_eventos_duplicados_no_fallan_ni_duplican`: Cláusula `ON CONFLICT(id) DO NOTHING` que garantiza que reintentos de guardado no alteren el estado ni dupliquen información (INV-13).
- `test_persistencia_tasas_y_eliminacion_inmutable`: Persistencia solo-insert; la anulación de una tasa se implementa mediante un nuevo evento inmutable `TasaEliminada` sin ejecutar jamás sentencias SQL `DELETE` o `UPDATE`.
- `test_persistencia_monedas_personalizadas_y_solo_insert`: Creación de monedas propias y proyección de catálogo libre de duplicados.
- `test_persistencia_moneda_base_cambiada_y_default_usd`: Proyección de la moneda base activa y valor por defecto `USD` ante libros limpios.
- `test_persistencia_local_archivo_sqlite_inv_16_rnf_01`: Autonomía y persistencia en archivo en disco sin dependencias de red.
- `test_the_exchange_flow_seccion_2_3`: Verificación integrada del flujo multimoneda de la especificación.

Ejecución:
```bash
cargo test -p infraestructura
```

### 4. Pruebas del Servidor Colaborativo (`server_cc`)
Valida la API REST, autenticación JWT con Argon2id, amistades bilaterales, grupos y partición determinista de gastos compartidos:
```bash
cargo test -p server_cc
```

### 5. Ejecución conjunta de todas las pruebas del Backend
Para ejecutar la totalidad de pruebas automatizadas del proyecto (libros personales y servidor central):
```bash
cargo test --workspace
```

---

## Reproducción del Escenario de la Sección 2.3 (The Exchange Flow)

Para reproducir automáticamente y de forma fidedigna el ejemplo ilustrativo de la **Sección 2.3** de la especificación técnica de la Entrega 4:

### Opción A: Prueba de Integración Oficial dentro del Repositorio
```bash
cargo test -p infraestructura --test the_exchange_flow_test -- --nocapture
```

### Opción B: Ejecutable E2E Offline de Stefano (Suite externa de verificación)
> **Nota:** `pruebas_stefano` es una suite de verificación end-to-end externa desarrollada como arnés complementario durante el laboratorio, ubicada en un directorio paralelo (`../pruebas_stefano`) fuera del árbol principal del repositorio. Si no se dispone de este directorio externo, utilice la **Opción A**, la cual ejecuta exactamente las mismas verificaciones de integración dentro del workspace.

```bash
cd ../pruebas_stefano
cargo run --bin verificar_entrega_4
```

### Secuencia del Flujo Verificado:
1. **Creación de Cuentas Financieras:**
   - Cuenta Mercantil: `88.700,00 VES`.
   - Efectivo USD: `200,00 USD`.
   - Binance USDT: `50,00 USDT`.
2. **Consolidación en Moneda Base VES:**
   - Se establece la moneda base en `VES`.
   - Se registran las tasas: `1 USD = 887,00 VES` (BCV) y `1 USDT = 1.000,00 VES` (casa de cambio).
   - Se ejecuta la consulta: las cuentas se convierten a VES (`88.700 + 177.400 + 50.000`), totalizando **316.100,00 VES** exactos sin tasa faltante.
3. **Cambio de Moneda Base a USD y Detección de Tasa Faltante:**
   - Se cambia la moneda base a `USD`.
   - El saldo de VES utiliza la tasa inversa de `USD -> VES` ($88.700 \div 887 = 100,00$ USD).
   - El saldo de USDT no posee tasa registrada directa hacia USD ni inversa de USD hacia USDT.
   - El sistema detecta la tasa faltante: **no muestra un total consolidado incorrecto (`total_consolidado = None`)**, preserva la lista completa de cuentas y emite un aviso explícito indicando que falta la tasa de `USDT` hacia `USD`.
4. **Resolución de la Tasa Faltante:**
   - Se registra la tasa `1 USDT = 1,00 USD`.
   - El total consolidado se recalcula automáticamente a **350,00 USD** exactos ($200 + 100 + 50$).
5. **Prueba de Autonomía y Reinicio en Frío:**
   - Se cierra la conexión a la base de datos SQLite y se simula el reinicio de la aplicación sin conexión a red ni servidor.
   - Se reabre el archivo local y se comprueba la preservación íntegra de todos los saldos, tasas y proyecciones.
