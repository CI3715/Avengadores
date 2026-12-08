# Manual de Instalación — Cuentas Claras

Cuentas Claras cuenta con instaladores para **Windows (`.msi`)**, **Linux (`.deb`)** y **Android (`.apk`)**.

## 1. Instalación para Usuarios Finales (Desde Release)

1. Abre la sección **Releases** del repositorio en GitHub y descarga, de la versión que quieras instalar:
   - **Windows:** el instalador `.msi`.
   - **Linux (Debian/Ubuntu):** el paquete `.deb`.
   - **Android:** el paquete `.apk` firmado.
   - `SHA256SUMS.txt` (para verificar la descarga). Cada Release incluye también `LICENSE` y `THIRD-PARTY-NOTICES`.
2. **Verifica la descarga (recomendado):**
   - Linux: `sha256sum -c SHA256SUMS.txt --ignore-missing`
   - Windows (PowerShell): `Get-FileHash .\<instalador>.msi -Algorithm SHA256` y compara el valor con la línea correspondiente de `SHA256SUMS.txt`.
3. **Instala:**
   - Windows: ejecuta el `.msi` y sigue el asistente.
   - Linux: `sudo apt install ./<paquete>.deb`
   - Android: abre el `.apk` desde el dispositivo o instálalo en un emulador con `adb install <paquete>.apk` (ver detalles abajo).
4. Abre **Cuentas Claras**. Las funciones personales y los informes trabajan **sin conexión**; tu libro financiero local se crea automáticamente la primera vez (`cuentas_claras.db`). Las funciones sociales (cuenta, amigos, grupos) usan el servidor central por HTTPS y requieren internet.

### Aviso de Windows SmartScreen

El instalador `.msi` no está firmado con un certificado de editor comercial, por lo que Windows puede mostrar **"Windows protegió su PC"**. Si descargaste el `.msi` desde el Release oficial del repositorio y su SHA-256 coincide con `SHA256SUMS.txt`:

1. Pulsa **Más información**.
2. Pulsa **Ejecutar de todas formas**.

### Instalación en Android (`.apk`)

El `.apk` se distribuye fuera de Google Play y está firmado con el keystore del equipo:

1. **En teléfono físico:** al abrir el `.apk` descargado, Android pedirá habilitar **Instalar aplicaciones desconocidas** para tu navegador o gestor de archivos. Acepta y confirma la instalación.
2. **En emulador Android (o vía USB con depuración activada):**
   ```bash
   adb install <paquete>.apk
   ```
3. Para actualizar a una nueva versión (ej. `v1.0.1` sobre `v1.0.0`), instala el nuevo `.apk` directamente encima (sin desinstalar antes) o usa `adb install -r <paquete>.apk`.

### Dónde se guarda tu libro (`cuentas_claras.db`) y cómo se conserva al actualizar

| Sistema | Ruta de los datos |
| :--- | :--- |
| Windows | `%APPDATA%\com.nando.tauri-app\` |
| Linux | `~/.local/share/com.nando.tauri-app/` |
| Android | Almacenamiento interno privado de la app (`com.nando.tauri_app`, resuelto vía `app_data_dir`) |

Para **actualizar** a una versión nueva (por ejemplo, de `v1.0.0` a `v1.0.1`), basta con ejecutar el instalador nuevo encima de la instalación existente (en Android, conservando la misma firma de keystore). El instalador reemplaza solo los programas; la carpeta de datos de arriba no se toca, así que tu libro y tus datos se conservan. Si quieres una copia extra de seguridad, usa la exportación de respaldo de la propia aplicación antes de actualizar. **No desinstales la app en Android ni borres la carpeta de datos** si quieres conservar tu libro.

## 2. Despliegue Local para Pruebas / Desarrollo
### Requisitos previos
- **Rust** (`rustup`, `rustc`, `cargo`) — edición 2021.
- **Node.js** (v20+) y `npm`.
- Prerrequisitos de **Tauri 2** según el sistema operativo ([guía oficial](https://v2.tauri.app/start/prerequisites/)).

### Levantar el servidor central (`server_cc`)
```bash
cd server_cc
cp .env.example .env   # Configura JWT_SECRET (mínimo 32 caracteres)
cargo run
```
El servidor quedará escuchando en `http://127.0.0.1:3000`.

### Levantar la aplicación de escritorio (`tauri-app`)
```bash
cd tauri-app
npm install
npm run tauri dev
```
La aplicación usa `http://127.0.0.1:3000` salvo que definas `SERVER_URL` antes de abrirla.

## 3. Servidor en Producción (Render) y Publicación de Releases

### Servidor central en Render (Free)
1. Crea un **Web Service** en Render a partir de este repositorio con entorno **Docker**:
   - *Dockerfile Path:* `server_cc/Dockerfile`
   - *Docker Build Context Directory:* `.` (raíz del repositorio)
2. Variables de entorno: `JWT_SECRET` (32 o más caracteres, obligatorio) y `JWT_EXPIRACION_MINUTOS=60`. Render inyecta `PORT`; el servidor lo usa si no defines `SERVER_PORT`. El host y la base de datos ya vienen configurados en la imagen.
3. **Desactiva Auto-Deploy** en el servicio, para que publicar una versión nueva del cliente en `main` no reinicie el servidor.
4. Render sirve el servicio por **HTTPS**. Anota la URL (`https://<servicio>.onrender.com`).

> El plan gratuito duerme el servicio tras 15 minutos sin tráfico: la primera petición puede tardar en responder. Despiértalo (por ejemplo abriendo `/ping`) antes de una demostración. La base SQLite del servidor vive dentro del contenedor, así que se pierde si el servicio se reconstruye o se reinicia desde cero.

### Publicar un Release
1. En GitHub, en **Settings → Secrets and variables → Actions**, define `SERVER_URL` (secret o variable de repositorio) con la URL HTTPS del servidor. El workflow rechaza URLs que no sean HTTPS o que apunten a `localhost`.
2. Crea y sube una etiqueta de versión:
   ```bash
   git tag v1.0.0
   git push origin v1.0.0
   ```
3. El workflow `Release` genera el `.msi` (Windows), el `.deb` (Linux) y el `.apk` firmado (Android) desde el mismo commit y publica el Release con los tres instaladores, `LICENSE`, `THIRD-PARTY-NOTICES` y `SHA256SUMS.txt`.
   - Para que el `.apk` quede firmado en el Release (`D-003`), deben estar definidos también los secretos `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` y `ANDROID_KEY_PASSWORD` en GitHub Actions.
