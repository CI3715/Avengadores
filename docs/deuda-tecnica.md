# Registro de Deuda Técnica — Cuentas Claras

## DT-01: Fallback Local de Almacenamiento de Token de Sesión (Keyring)

- **Módulo Afectado:** `tauri-app/src-tauri/src/sesion/keyring_almacen.rs`
- **Requerimientos Relacionados:** RES-07, RNF-17, RF-SOC-03.
- **Fecha de Registro:** 9 de Noviembre de 2026 (Entrega 5).
- **Responsable:** José Alejandro Blanco Rojas.

### Contexto
El requerimiento **RES-07** especifica que el token de sesión (JWT) debe almacenarse en el servicio seguro de credenciales del sistema operativo:
- **Windows:** Credential Manager
- **Linux:** Secret Service API (vía D-Bus / GNOME Keyring / KWallet)
- **macOS:** Keychain Services

Sin embargo, en entornos de desarrollo desprovistos de interfaz gráfica (como Windows Subsystem for Linux - WSL sin D-Bus activo, contenedores Docker de CI/CD o servidores headless de pruebas), las llamadas a `keyring::Entry` pueden fallar por falta de un demonio de almacenamiento de secretos activo (`NoStorageService` o `PlatformFailure`).

### Decisión de Resiliencia (Fallback)
Para garantizar la **autonomía y resiliencia offline (RNF-17)** sin impedir la ejecución del cliente de escritorio en entornos WSL / CI:
1. Se intenta almacenar, recuperar y borrar el token prioritariamente a través de `keyring::Entry`.
2. Si el almacén de secretos del sistema operativo no se encuentra disponible o rechaza la operación, el módulo conmuta automáticamente a un archivo local de fallback (`.token_sesion_fallback`) ubicado dentro del directorio de datos de la aplicación (`APPDATA` en Windows o `~/.local/share/com.nando.tauri-app/` en Linux).
3. Al cerrar sesión (`cerrar_sesion`), el token es purgado tanto del keyring como del archivo de fallback.

### Plan de Mitigación Futuro
Para entornos de producción finales, evaluar la incorporación de cifrado simétrico en reposo (ej. AES-GCM) derivado de una clave local de máquina para el archivo de fallback cuando el llavero del SO no esté presente.
