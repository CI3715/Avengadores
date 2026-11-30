# Manual de Instalación — Cuentas Claras

## 1. Instalación para Usuarios Finales (Desde Release)
1. Descarga el instalador correspondiente a tu sistema operativo desde la sección **Releases** del repositorio en GitHub:
   - **Windows:** archivo `.msi` o `.exe`
   - **Linux:** archivo `.deb` o `.AppImage`
   - **Android:** archivo `.apk`
2. Ejecuta el instalador y abre **Cuentas Claras**.
3. La aplicación funciona **100% offline** desde el primer momento: tu libro financiero local se crea automáticamente en el directorio de datos del sistema (`cuentas_claras.db`).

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
