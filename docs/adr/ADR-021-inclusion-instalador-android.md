# ADR-021: Inclusión del Instalador Android (`.apk`) Firmado en el Pipeline de Releases

* **Estado:** Aceptada (amplía ADR-020)
* **Fecha:** 2026-12-08
* **Decisores:** Equipo Avengadores

## Contexto
En [ADR-020](ADR-020-despliegue-servidor-produccion.md) se había limitado el pipeline `.github/workflows/release.yml` a instaladores de escritorio (`.msi` y `.deb`). Posteriormente se confirmó que, aunque la interfaz fue pensada para escritorio, Tauri v2 permite compilar el instalador `.apk` para Android desde el mismo código fuente y debe distribuirse en el mismo GitHub Release (`ESC-11`, `RNF-11`), firmado de forma segura con el keystore del equipo (deuda `D-003`) y conectado al mismo servidor HTTPS en Render (`RNF-06`).

## Decisión
* **Proyecto Android en Tauri (`tauri-app/src-tauri/gen/android/`):** Inicializar mediante `npx tauri android init` y versionar el proyecto Gradle/Kotlin resultante, manteniendo `<uses-permission android:name="android.permission.INTERNET" />` y `usesCleartextTraffic="false"` en `release` para exigir HTTPS hacia Render.
* **Firma segura en Gradle (`D-003`):** Configurar `signingConfigs.create("release")` en `tauri-app/src-tauri/gen/android/app/build.gradle.kts` leyendo exclusivamente variables de entorno (`ANDROID_KEYSTORE_PATH`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`). Ningún keystore ni contraseña se guarda en el repositorio.
* **Job paralelo en `.github/workflows/release.yml`:** Agregar el job `android-apk` en `ubuntu-latest` con Java 17, Android SDK/NDK y los targets Rust `aarch64-linux-android` y `armv7-linux-androideabi`, inyectando `SERVER_URL` desde GitHub Secrets, decodificando `ANDROID_KEYSTORE_BASE64` de manera temporal en `$RUNNER_TEMP`, firmando el `.apk` universal, incluyéndolo en `SHA256SUMS.txt` y publicándolo junto a `.msi` y `.deb`.

## Alternativas consideradas
* **Publicar `.apk` sin firmar (`-unsigned.apk`):** Descartada porque Android rechaza instalar APKs sin firma y no resuelve la deuda `D-003`.
* **Guardar el archivo `.keystore` o sus contraseñas dentro del repositorio:** Descartada por seguridad (`RES-07`); todas las credenciales viven únicamente en GitHub Secrets.

## Consecuencias
* Al crear un tag `v*`, GitHub Actions produce desde el mismo commit los tres instaladores (`.msi`, `.deb`, `.apk`), `LICENSE`, `THIRD-PARTY-NOTICES` y `SHA256SUMS.txt`.
* Instalar una nueva versión del `.apk` sobre una anterior conserva `cuentas_claras.db` en el almacenamiento privado de la app siempre que se firme con el mismo keystore.
