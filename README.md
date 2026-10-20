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

para prender el servidor nos colocamos dentro del directorio "server_cc" y ejecutamos "cargo run".
esto va a dejar esa terminal pensando.

en otra terminal, colocarse dentro de "tauri-app" y ejecutar "npm run tauri dev"


## Almacenamiento Local (SQLite)
La base de datos local del libro personal no requiere instalar ningun motor externo (RES-05, RNF-12). Los datos se almacenan en SQLite embebido en el directorio estandar de datos:
- Linux / WSL: `~/.local/share/com.nando.tauri-app/cuentas_claras.db`
- Windows: `%APPDATA%\com.nando.tauri-app\cuentas_claras.db`

## Pruebas Automatizadas

Las pruebas unitarias se ejecutan sin base de datos ni red mediante repositorios en memoria, verificando las invariantes y reglas de negocio:

### 1. Pruebas de Dominio (`crates/dominio`)
Valida las invariantes del modelo financiero:
- `monto_decimal_scale_validation`: Precision decimal exacta sin coma flotante y validacion de escala segun la moneda (INV-01, INV-03).
- `sumar_distintas_monedas_error`: Prohibicion estricta de sumar montos de monedas distintas sin tasa explicita (INV-02).
- `cuenta_moneda_immutable`: Inmutabilidad de la moneda asignada a la cuenta tras su creacion (INV-18).

Ejecucion:
```bash
cargo test -p dominio
```

### 2. Pruebas de Aplicacion (`crates/aplicacion`)
Valida la orquestacion de casos de uso con repositorio en memoria (`RepositorioEnMemoriaFake`):
- Catalogo base de monedas soportadas (RF-CAM-01).
- Validaciones de creacion de cuenta: nombre obligatorio, unicidad insensible a mayusculas/minusculas, moneda valida, tipo soportado y saldo inicial no negativo (RF-LIB-01).
- Creacion de las tres cuentas requeridas (efectivo en VES, banco en USD y billetera digital en USDT).
- Proyeccion del libro de cuentas ordenada alfabeticamente y calculo de subtotales independientes por moneda (INV-02).
- Idempotencia del libro ante recepcion de eventos duplicados (INV-13).

Ejecucion:
```bash
cargo test -p aplicacion
```

### Ejecucion conjunta de todas las pruebas:
```bash
cargo test -p dominio -p aplicacion
```
