# ADR-013: Selección del Esquema Criptográfico (XChaCha20-Poly1305 + Argon2id) para Respaldo y Sincronización Personal

* **Estado:** Aceptada
* **Fecha:** 2026-11-24
* **Decisor:** Stefano Casale Pérez (Líder Técnico Backend)
* **Requerimientos asociados:** RF-INT-01, RF-INT-05, RF-INT-06, RNF-01, RNF-04, RNF-10, INV-16.

---

## 1. Contexto

A partir de la Entrega 8, el sistema *Cuentas Claras* implementa la exportación de copias de seguridad personales y la sincronización multi-dispositivo directa entre terminales del usuario (vía repositorio Git remoto privado o carpeta compartida tipo Syncthing/Dropbox), con **cero participación del servidor central** (`server_cc`).

Debido a que los archivos de lote y respaldos residen en entornos de almacenamiento que pueden ser públicos o compartidos (cloud storage, Git hosting), el sistema exige:
1. **Confidencialidad Absoluta y Privacidad Local-First (INV-16 / RF-INT-06):** Ningún actor intermedio con acceso al medio de sincronización debe poder leer cuentas, saldos, categorías ni movimientos contables.
2. **Cifrado Autenticado (AEAD):** Cualquier intento de manipulación accidental o maliciosa de los archivos de lote debe ser detectado de forma determinista, impidiendo la corrupción del libro local.
3. **Seguridad contra Ataques de Fuerza Bruta en Clientes Descentralizados:** Las frases de paso suministradas por el usuario (mínimo 12 caracteres) deben resistir ataques de diccionario y computación paralela acelerada por hardware (GPUs y ASICs).
4. **Ausencia de Coordinador Central de Nonces:** Dado que los dispositivos sincronizan de forma descentralizada y offline, no existe un contador central o secuencia global compartida para emitir números de un solo uso (*nonces*) monótonos crecientes.

---

## 2. Opciones Consideradas

### Opción 1: AES-256-GCM con PBKDF2-HMAC-SHA256
* **Ventajas:** Estándar industrial ampliamente difundido y acelerado por hardware en arquitecturas x86_64 con instrucciones AES-NI.
* **Desventajas:**
  * **Vulnerabilidad a Colisión de Nonce en Sistemas Descentralizados:** El nonce estándar de AES-GCM es de solo **96 bits (12 bytes)**. En sistemas descentralizados donde múltiples dispositivos generan nonces puramente aleatorios sin coordinación central, el límite de seguridad (paradoja del cumpleaños) reduce el margen seguro a unas pocas decenas de miles de mensajes antes de que exista riesgo estadístico inaceptable de colisión clave-nonce. Una sola colisión de nonce en AES-GCM destruye la autenticidad y permite recuperar la clave de autenticación GHASH.
  * **Debilidad de PBKDF2 frente a GPUs:** PBKDF2 no tiene costo de memoria (*memory-hard*), lo que permite a atacantes ejecutar millones de intentos por segundo en clústeres de GPUs comerciales.

### Opción 2: XChaCha20-Poly1305 con KDF Argon2id (RFC 9106)
* **Ventajas:**
  * **Nonce Extendido de 192 bits (24 bytes):** Permite generar nonces puramente aleatorios mediante `OsRng` sin ningún riesgo de colisión matemática ($2^{-96}$ de probabilidad), haciéndolo ideal para entornos multi-dispositivo locales sin servidor de sincronización.
  * **Resistencia a Ataques de Canal Lateral:** A diferencia de AES (cuyas tablas S-Box pueden filtrar tiempos en microprocesadores sin instrucciones AES dedicadas), ChaCha20 se apoya en operaciones ARX (Add-Rotate-Xor) que se ejecutan en tiempo constante en cualquier arquitectura de CPU.
  * **Autenticidad Criptográfica con Poly1305:** Genera una etiqueta MAC de 16 bytes que valida la integridad exacta del payload cifrado y de los datos adicionales, garantizando que archivos alterados fallen inmediatamente con el mensaje *"Frase de paso incorrecta o archivo dañado"* sin corromper la base de datos local.
  * **KDF Memory-Hard con Argon2id:** Ganador del concurso *Password Hashing Competition* (RFC 9106), combina la resistencia de Argon2d contra ataques de canal lateral con la resistencia de Argon2i contra GPUs/ASICs. Configurado con **64 MB de memoria (65536 KiB), 3 iteraciones y 4 hilos**, impone una barrera física infranqueable contra ataques de fuerza bruta masivos sin generar latencia perceptible al usuario (~300-500 ms).
* **Desventajas:**
  * No utiliza aceleración por hardware AES-NI nativa, pero la velocidad en software de ChaCha20 en procesadores modernos supera ampliamente los 1-2 GB/s, más que suficiente para volúmenes de libros financieros personales.

---

## 3. Decisión

Se adopta **XChaCha20-Poly1305** como algoritmo de cifrado autenticado (AEAD) y **Argon2id v19** como función lenta de derivación de claves (KDF), implementados a través de los crates estándar de la comunidad Rust:
* `chacha20poly1305 = "0.10"`
* `argon2 = "0.5"`
* `rand_core = { version = "0.6", features = ["std"] }`

### Estructura de la Cabecera de Respaldo Cifrado (73 bytes exactos)
El archivo empaquetado antepone una cabecera binaria pública que **revela cero datos del libro personal** (RF-INT-06 / INV-16):
1. `[0..4]` Magic Bytes: `b"CCBK"` (4 bytes).
2. `[4..5]` Versión de Formato: `0x01` (1 byte).
3. `[5..17]` Parámetros KDF (12 bytes little-endian): `memoria_kib` (4B), `iteraciones` (4B), `paralelismo` (4B).
4. `[17..49]` Sal Aleatoria: 32 bytes criptográficamente seguros generados con `OsRng`.
5. `[49..73]` Nonce Aleatorio: 24 bytes criptográficamente seguros para XChaCha20.
6. `[73..]` Payload Cifrado: Ciphertext concatenado con Auth Tag Poly1305 (16 bytes).

---

## 4. Consecuencias y Mitigaciones

* **Positivas:**
  * Garantía matemática de no colisión de nonces en sincronizaciones concurrentes y descentralizadas.
  * Cumplimiento estricto de los requerimientos RF-INT-06, RNF-01 e INV-16.
  * Detección instantánea de contraseñas incorrectas o archivos manipulados con fallo seguro antes de escribir en SQLite.
* **Mitigaciones:**
  * El consumo de memoria de 64 MB durante la derivación de clave está acotado en tiempo y ocurre únicamente en la acción puntual de exportación, importación o sincronización de lotes, sin afectar la memoria base de la aplicación de escritorio.
