# Guía de Usuario: Cómo Sincronizar con Git o con Carpeta Compartida

*Cuentas Claras · Sincronización Multi-Dispositivo y Respaldo Personal (Entrega 8)*

---

## 1. Introducción y Principios de Privacidad

En **Cuentas Claras**, tu información contable personal (cuentas, ingresos, gastos, movimientos y saldos) te pertenece exclusivamente a ti. A diferencia de las funciones de grupos sociales, **el servidor central de Cuentas Claras no interviene en la sincronización personal** (`RNF-01`, `INV-16`).

Toda la sincronización entre tus dispositivos propios (laptop, computadora de escritorio, etc.) se realiza directamente mediante dos opciones bajo tu control:
1. **Carpeta Compartida:** A través de un servicio de almacenamiento que ya uses (Dropbox, Syncthing, Google Drive, Nextcloud o una carpeta en red local).
2. **Repositorio Git Privado:** A través de un repositorio Git propio (GitHub privado, GitLab o servidor Git autohospedado).

---

## 2. Seguridad y Cifrado de Extremo a Extremo

Tanto si sincronizas por Git como por carpeta compartida:
* **Cifrado Fuerte:** Todos los lotes se cifran antes de salir de tu computadora mediante **XChaCha20-Poly1305** y derivación de clave con **Argon2id** (`RF-INT-06`).
* **Cero Fuga de Metadatos:** Nadie con acceso a tu carpeta de Dropbox o a tu repositorio de GitHub puede leer tus transacciones ni tus cuentas; solo ven archivos binarios cifrados.
* **Almacenamiento Seguro de Credenciales:** Tu frase de paso y tus tokens de acceso a Git se guardan en el llavero seguro nativo de tu sistema operativo (**Windows Credential Manager** / **Secret Service de Linux** / **macOS Keychain**) (`RES-07`, `RF-INT-05`). Nunca se guardan en texto plano en el libro ni en los archivos de lote.

---

## 3. Opción A: Sincronización con Carpeta Compartida

Esta opción es ideal si utilizas herramientas de sincronización de archivos como **Syncthing**, **Dropbox**, **Google Drive** o una carpeta compartida en tu red local.

### Paso 1: Configurar la Carpeta en el Primer Dispositivo
1. Abre **Cuentas Claras** en tu primer dispositivo (ej. tu laptop).
2. Ve a la sección **Ajustes > Sincronización**.
3. En **Tipo de Destino**, selecciona `Carpeta Compartida`.
4. Elige la ruta de la carpeta compartida en tu disco local (ejemplo: `C:\Users\tu_usuario\Dropbox\CuentasClarasSync` o `/home/usuario/Syncthing/CuentasClarasSync`).
5. Ingresa una **Frase de Paso** segura de al menos 12 caracteres y confírmala.
6. Haz clic en **Guardar Configuración**.
7. Haz clic en el botón **Sincronizar Ahora**. La aplicación creará la estructura y subirá tus movimientos iniciales.

### Paso 2: Conectar un Segundo Dispositivo
1. Abre **Cuentas Claras** en tu segundo dispositivo (ej. tu PC de escritorio).
2. Ve a **Ajustes > Sincronización**.
3. Selecciona `Carpeta Compartida` y apunta a la misma carpeta sincronizada.
4. Introduce exactamente la **misma Frase de Paso** que configuraste en el primer dispositivo.
5. Haz clic en **Guardar Configuración** y luego en **Sincronizar Ahora**.
6. ¡Listo! La aplicación leerá los lotes de tu laptop, los descifrará y restaurará todas tus cuentas y saldos de forma idéntica.

---

## 4. Opción B: Sincronización con Repositorio Git Privado

Esta opción es ideal para desarrolladores y usuarios avanzados que desean un historial versionado y descentralizado sin depender de servicios de almacenamiento de carpetas.

### Paso 1: Crear el Repositorio Remoto
1. Crea un repositorio **privado** en tu plataforma Git preferida (GitHub, GitLab, Codeberg, etc.) llamado por ejemplo `mis-cuentas-claras-sync`.
2. Genera un **Personal Access Token (PAT)** con permisos de lectura y escritura de repositorios.

### Paso 2: Configurar el Primer Dispositivo
1. En **Cuentas Claras**, entra a **Ajustes > Sincronización**.
2. En **Tipo de Destino**, selecciona `Repositorio Git`.
3. Selecciona una carpeta local donde se almacenará el clon del repositorio.
4. Introduce la **URL Remota de Git** (ejemplo: `https://github.com/tu_usuario/mis-cuentas-claras-sync.git`).
5. En **Rama**, indica `main`.
6. En **Credenciales / Token**, pega tu Personal Access Token (se almacenará de forma segura en el llavero del sistema).
7. Escribe tu **Frase de Paso** (mínimo 12 caracteres).
8. Haz clic en **Guardar y Sincronizar**. La app creará el commit inicial y empujará tus lotes cifrados al repositorio remoto.

### Paso 3: Conectar Dispositivos Adicionales
1. En tu otro dispositivo, ve a **Ajustes > Sincronización**.
2. Selecciona `Repositorio Git`, la misma URL remota, tus credenciales y la misma frase de paso.
3. Haz clic en **Sincronizar Ahora**.

---

## 5. ¿Cómo Funciona la Arquitectura Libre de Conflictos?

En sistemas tradicionales, si registras movimientos sin conexión en tu laptop y en tu PC al mismo tiempo, al conectarte se producen molestos conflictos de edición (*merge conflicts* o copias en conflicto de Dropbox).

**Cuentas Claras resuelve esto por diseño:**
* **Carpetas Aisladas por Dispositivo:** Cada dispositivo escribe exclusivamente en su propia subcarpeta:
  ```
  destino_sincronizacion/
  ├── laptop_jose/
  │   ├── lote_laptop_jose_00000001.bin
  │   └── lote_laptop_jose_00000002.bin
  └── pc_escritorio/
      └── lote_pc_escritorio_00000001.bin
  ```
* **Escritura Atómica (`.tmp -> .bin`):** Cada archivo se escribe primero con extensión `.tmp` y luego se renombra atómicamente. De este modo, si la conexión se interrumpe o la app se cierra a medio guardar, ningún otro dispositivo leerá jamás un archivo corrupto o incompleto.
* **Fusión de Eventos (CRDT):** Al sincronizar, la app une los conjuntos de eventos de todos los dispositivos. Dos dispositivos con los mismos lotes siempre convergen al mismo estado y a los mismos saldos exactos, sin importar en qué orden se hayan sincronizado (`INV-13`, `INV-14`, `INV-05`).

---

## 6. Mensajes y Solución de Problemas Frecuentes (`RNF-18`)

| Mensaje en Pantalla | Causa | Solución |
| :--- | :--- | :--- |
| **"Frase de paso incorrecta o archivo dañado"** | La contraseña ingresada no coincide con la del dispositivo que creó el lote, o el archivo fue alterado. | Revisa que estés ingresando exactamente la misma frase de paso en ambos equipos. |
| **"Las credenciales fueron rechazadas; cómo actualizarlas"** | Tu token de acceso personal de Git caducó o es inválido. | Genera un nuevo token en GitHub/GitLab y actualízalo en **Ajustes > Sincronización**. |
| **"No se pudo llegar al repositorio o a la carpeta; se reintentará"** | No hay conexión a internet o la carpeta de red no está montada. | Tus movimientos locales están seguros. La sincronización se reanudará automáticamente al volver la conexión. |
| **"Versión de formato no soportada"** | Un dispositivo tiene una versión más nueva de la aplicación con un formato superior. | Actualiza Cuentas Claras a la última versión en todos tus dispositivos. |
