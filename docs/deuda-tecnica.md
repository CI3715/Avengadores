# Registro de Deuda Técnica — Cuentas Claras

## D-001 — Fallback en texto plano para token de sesión sin keyring del SO
- estado: pendiente

- **Que y donde:** Cuando falla el almacén nativo de credenciales (keyring::Entry con errores NoStorageService o PlatformFailure), el JWT de sesión se guarda sin cifrar en el archivo local .token_sesion_fallback dentro del directorio de datos de la aplicación (APPDATA en Windows o ~/.local/share/com.nando.tauri-app/ en Linux) (tauri-app/src-tauri/src/sesion/keyring_almacen.rs).

- **Por que se acepto:** Garantizar la continuidad del desarrollo, la ejecución en entornos headless (WSL sin D-Bus, contenedores Docker de CI/CD) y la resiliencia offline (RNF-17) sin bloquear el flujo de autenticación cuando no existe un servicio de secretos activo.

- **Impacto si no se paga:** En entornos de producción sin un keyring disponible (por ejemplo, distribuciones Linux minimalistas o gestores de ventanas sin demonio Secret Service), el token JWT queda expuesto en texto plano en el sistema de archivos local, incumpliendo parcialmente el aislamiento seguro exigido por RES-07 ante acceso no autorizado al perfil de usuario.

- **Como resolverla:**
	1) Integrar una crate de cifrado autenticado en Rust (como aes-gcm o chacha20poly1305) en Cargo.toml. 
	2) Derivar una clave local vinculada al identificador único de la máquina o al contexto del usuario. 
	3) Cifrar el contenido antes de escribir .token_sesion_fallback y descifrarlo al leer en keyring_almacen.rs, manteniendo la purga completa en cerrar_sesion — estimacion: 4 h

- **Condicion de disparo:** Antes del despliegue de la versión de producción final (Release 1.0) o al iniciar la auditoría de seguridad sobre los requerimientos RES-07 y RF-SOC-03.
