# Especificación del Formato de Exportación y Copia de Seguridad (CCBK v1)

Este documento especifica la estructura técnica, serialización y reglas criptográficas para las copias de seguridad personales y exportaciones de eventos en **Cuentas Claras**, conforme a los requerimientos de la Entrega 8.

---

## 1. Formato en Texto Plano (NDJSON / JSON Lines)

Cuando la copia de seguridad se genera sin frase de paso o tras el descifrado exitoso, el contenido se estructura como un flujo de líneas JSON precedido por una línea de encabezado canónico.

### 1.1 Encabezado de Metadatos
La primera línea del archivo contiene metadatos de validación delimitados por tuberías (`|`):
```text
CC_EXPORT_V1|<timestamp_iso8601>|<cantidad_eventos>
```

- **Prefijo de Formato:** `CC_EXPORT_V1` (constante para verificación de compatibilidad).
- **Timestamp ISO 8601:** Fecha y hora UTC de la exportación (ej. `2026-11-24T12:00:00Z`).
- **Cantidad de Eventos:** Entero positivo que indica cuántos registros de eventos contiene el cuerpo.

### 1.2 Cuerpo de Eventos (JSON Lines)
A partir de la segunda línea, cada registro corresponde a un evento unitario del libro de eventos (`EventoLibro`), serializado mediante representación etiquetada adyacente (`{"tipo_evento":"...","datos":{...}}`) con los montos decimales codificados como cadenas exactas (`serde-with-str`) en una única línea terminada en `\n` (NDJSON):

```json
{"tipo_evento":"MovimientoRegistrado","datos":{"id":"123e4567-e89b-12d3-a456-426614174000","cuenta_id":"00000000-0000-0000-0000-000000000001","tipo":"Gasto","monto":{"cantidad":"150.00","moneda":"USD"},"categoria_id":"cat-alim","descripcion":"Compra supermercado","fecha":"2026-11-24","timestamp":"2026-11-24T10:15:30Z","dispositivo_origen":"laptop-stefano"}}
{"tipo_evento":"GastoDeGrupoAplicado","datos":{"id":"6ba7b810-9dad-11d1-80b4-00c04fd430c8","evento_servidor_id":"SRV-TX-8891","grupo_id":"grp-1","gasto_id":"gas-1","cuenta_id":"00000000-0000-0000-0000-000000000001","monto":{"cantidad":"45.00","moneda":"USD"},"descripcion":"Cena grupal","fecha":"2026-11-20","incluye_redondeo":false,"timestamp":"2026-11-20T00:00:00Z","dispositivo_origen":"servidor"}}
```

---

## 2. Formato Binario Cifrado (XChaCha20-Poly1305 + Argon2id)

Cuando el usuario protege la copia de seguridad con una frase de paso, el payload NDJSON completo se cifra mediante **XChaCha20-Poly1305** con una clave de 256 bits derivada con **Argon2id**.

El archivo resultante (`.ccbk`) es un binario que consta de un encabezado fijo de 73 bytes seguido del texto cifrado autenticado.

### 2.1 Estructura del Encabezado Binario (73 bytes)

| Offset (Bytes) | Campo | Tamaño | Tipo | Descripción |
| :--- | :--- | :--- | :--- | :--- |
| `0..4` | **Magic Bytes** | 4 bytes | `[u8; 4]` | Cadena ASCII canónica `b"CCBK"` (`0x43, 0x42, 0x4B, 0x4B`). |
| `4..5` | **Versión Formato** | 1 byte | `u8` | `0x01` para la versión 1. |
| `5..9` | **Memoria KiB** | 4 bytes | `u32` (LE) | Costo de memoria Argon2id (Default: 65,536 KiB = 64 MiB). |
| `9..13` | **Iteraciones** | 4 bytes | `u32` (LE) | Costo de tiempo Argon2id (Default: 3 iteraciones). |
| `13..17` | **Paralelismo** | 4 bytes | `u32` (LE) | Grado de paralelismo Argon2id (Default: 4 hilos). |
| `17..49` | **Salt KDF** | 32 bytes | `[u8; 32]` | Sal criptográfica aleatoria para derivación Argon2id. |
| `49..73` | **Nonce Cifrado** | 24 bytes | `[u8; 24]` | Nonce extendido aleatorio para XChaCha20. |

*(LE = Little-Endian)*

### 2.2 Payload Cifrado (`73..EOF`)
- Contiene el resultado del cifrado AEAD XChaCha20-Poly1305 aplicado sobre los bytes UTF-8 del archivo NDJSON en texto plano.
- Los últimos 16 bytes del payload corresponden al tag de autenticación Poly1305 (128 bits).
- Cualquier alteración del encabezado o del payload resulta en un fallo criptográfico durante la verificación de Poly1305, produciendo el error estandarizado: `"Frase de paso incorrecta o archivo dañado"`.

---

## 3. Reglas de Fusión e Invariantes de Integridad

Al importar una copia de seguridad o fusionar eventos provenientes de sincronización:

1. **Unión Idempotente (INV-13 / INV-14):**
   - Si un evento entrante tiene el mismo UUID que un evento existente en el libro local y su contenido coincide exactamente, se clasifica como `ResultadoFusion::YaExistente` y se omite silenciosamente sin duplicar el registro.
2. **Detección Estricta de Colisión (RF-INT-02):**
   - Si un evento entrante tiene el mismo UUID que un evento preexistente pero su contenido difiere (e.g. monto, categoría o timestamp distinto), el sistema rechaza la importación como `ResultadoFusion::RechazadoColision`. Esto previene la corrupción del historial y alerta al usuario sobre inconsistencias graves de procedencia.
3. **Orden Canónico Determinista (INV-05):**
   - Todos los lotes de eventos deben ordenarse canónicamente aplicando la tupla jerárquica:
     `timestamp` (ascendente) $\to$ `dispositivo_origen` (alfabético ascendente) $\to$ `id` (léxicográfico ascendente).
4. **Derivación Determinista de Eventos de Servidor:**
   - Para cuotas y transacciones de grupo provenientes del backend de la Entrega 7, el `id` se deriva de forma determinista mediante UUID v5 usando el espacio de nombres `UUID::NAMESPACE_OID` y el identificador original del servidor (`Uuid::new_v5(&Uuid::NAMESPACE_OID, evento_servidor_id.as_bytes())`). El `dispositivo_origen` se fija a `"servidor"`. Esto asegura que dos dispositivos locales que sincronicen la misma cuota del servidor generen eventos idénticos byte por byte.
