# Arquitectura y flujos de Cuentas Claras

## Contexto

La aplicación Tauri mantiene el libro personal en SQLite local. El servidor
Axum administra identidad, amistades, grupos, gastos compartidos y cuotas.
El servidor colaborativo no recibe el saldo ni el libro personal por estos
endpoints. La sincronización personal usa un destino de carpeta o Git
configurado por el usuario y debe distinguirse del servidor colaborativo.

```mermaid
flowchart TB
    U["Usuario"] --> APP["Aplicación Tauri"]
    APP --> LOCAL["Libro personal en SQLite"]
    APP --> API["API colaborativa Axum"]
    APP --> DEST["Destino personal: carpeta o Git"]
    API --> DB["SQLite del servidor"]
```

## Componentes y ubicación

| Componente | Ubicación | Responsabilidad |
| --- | --- | --- |
| Pantallas React | `tauri-app/src` | Presentación y llamadas IPC |
| Comandos Tauri | `tauri-app/src-tauri/src/lib.rs` | Coordinar casos de uso, sesión y cliente remoto |
| Dominio | `crates/dominio/src` | Tipos, invariantes y eventos del libro |
| Aplicación y puertos | `crates/aplicacion/src` | Casos de uso y contratos de adaptadores |
| Adaptadores de persistencia y cifrado | `crates/infraestructura/src` | SQLite local y respaldo cifrado |
| TransporteCarpetaCompartida y TransporteGit | `tauri-app/src-tauri/src/adaptadores` | Implementar `TransporteSincronizacion` |
| Orquestador y persistencia de sincronización | `tauri-app/src-tauri/src/sincronizacion` | Cursores, cuotas, copias locales y cola |
| API colaborativa | `server_cc/src/handlers` | Validar y responder solicitudes HTTP |
| Base del servidor | `server_cc/src/db.rs` y `db/migraciones.rs` | Transacciones, consultas y migraciones versionadas |

Las operaciones SQLite de los handlers se ejecutan en `spawn_blocking`.
La conexión compartida sigue protegida por un mutex; esto no equivale a un
pool de conexiones ni elimina la serialización de las escrituras.

```mermaid
flowchart TB
    LIB["tauri-app/src-tauri/src/lib.rs\n(Adaptador Conductor IPC)"] --> UC["crates/aplicacion\n(Casos de Uso + DTOs)"]
    UC --> DOM["crates/dominio\n(Entidades, Invariantes, EventoLibro, CRDT)"]
    UC --> PORTS["crates/aplicacion/puertos\n(Traits: RepositorioLibro, Reloj, GeneradorId,\nCifradorRespaldo, TransporteSincronizacion)"]
    INFRA["crates/infraestructura\n(RepositorioSqlite, CifradorXChaCha20)"] -.->|"implementa"| PORTS
    ADAPT["tauri-app/src-tauri/src/adaptadores\n(TransporteCarpeta, TransporteGit)"] -.->|"implementa"| PORTS
```

## Amistades e invitación a grupo

```mermaid
sequenceDiagram
    actor A as Usuario A
    actor B as Usuario B
    participant S as server_cc (Axum)
    A->>S: GET /usuarios?usuario=nombre_exacto
    S-->>A: Perfil público sin correo
    A->>S: POST /amistades con usuario_id de B
    S-->>A: 201 solicitud pendiente
    B->>S: POST /amistades/{id}/respuesta con aceptar=true
    S-->>B: 200 amistad aceptada
    A->>S: POST /grupos
    S-->>A: 201 grupo y precisión decimal
    A->>S: POST /grupos/{id}/miembros con usuario_id de B
    B->>S: POST /grupos/{id}/miembros/yo/respuesta con aceptar=true
    S-->>B: 200 miembro aceptado (puede recibir cuotas en su libro)
```

Las invitaciones de amistad se comprueban y escriben en una transacción.
Un índice único impide más de un vínculo pendiente o aceptado por pareja.
La respuesta valida destinatario y estado pendiente en la misma transacción.

## Gasto compartido y libro personal

```mermaid
sequenceDiagram
    participant T as Aplicación Tauri
    participant S as Servidor
    participant D as SQLite servidor
    participant L as SQLite local
    T->>S: POST /grupos/{id}/gastos con Idempotency-Key
    S->>S: Validar miembros y calcular reparto
    S->>D: BEGIN IMMEDIATE
    S->>D: Consultar clave por usuario y ruta
    S->>D: Guardar gasto, cuotas, cambios y respuesta si es nuevo
    S->>D: COMMIT
    S-->>T: 201 nuevo o 200 con el mismo gasto
    T->>S: GET /cambios?desde=cursor
    S-->>T: Cuotas, nuevo_cursor y quedan_mas
    T->>L: Aplicar cuota una vez y avanzar cursor en transacción
```

La respuesta del registro contiene el gasto y sus divisiones. Los balances
se consultan mediante `GET /grupos/{id}`; no se devuelven dentro del gasto.
El reparto usa la precisión almacenada en el grupo, entre 2 y 8 decimales.
Un contenido diferente con la misma clave y ruta devuelve 409. Las claves
no caducan automáticamente mientras no exista un plazo de reintentos offline.
La protección requiere conservar la base del servidor.

Sin conexión, Tauri conserva el gasto y su clave en la cola local. El reenvío
reutiliza esa clave. Las cuotas recibidas que no tienen cuenta compatible
se mantienen pendientes de aplicar; es un estado distinto de pendiente de envío.

## Sincronización personal descentralizada

El orquestador exporta eventos, prepara lotes cifrados y los intercambia
mediante el puerto `TransporteSincronizacion`. Los adaptadores de carpeta y
Git viven en Tauri, no en `crates/infraestructura`. Al recibir lotes se verifica
su contenido y se incorporan eventos nuevos sin duplicar los existentes.
La copia de seguridad manual y el intercambio de lotes son flujos distintos.

## Contrato y despliegue

El contrato HTTP está en `docs/openapi.yaml`. `/ping.version` y `info.version`
coinciden con `server_cc/Cargo.toml`; la versión del instalador Tauri puede ser distinta.
CI valida OpenAPI y comprueba nombres de campos, rutas y códigos de error.
Los ADR describen decisiones de despliegue; su existencia no demuestra que
un volumen persistente o una publicación concreta estén activos en el proveedor.
