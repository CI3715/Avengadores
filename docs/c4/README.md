# Diagramas de Arquitectura C4 y Secuencia — Cuentas Claras

Documentación visual conforme a la Sección 2.7 de la Guía Técnica del Proyecto.

---

## Nivel 1: Diagrama de Contexto del Sistema

```mermaid
flowchart LR
    U["Usuario (Desktop / Móvil)"] --> APP["Aplicación Cuentas Claras\n(Tauri 2 + Rust + React)"]
    APP -->|"HTTPS / JSON (JWT)\nSolo identidad, grupos y cuotas"| SRV["Servidor Colaborativo\n(server_cc - Axum)"]
    APP -->|"Archivos cifrados .ccbk\n(Sin servidor central)"| SYNC["Carpeta Compartida / Git\n(Sincronización Personal)"]
```

---

## Nivel 2: Diagrama de Contenedores

```mermaid
flowchart TB
    subgraph Dispositivo["Dispositivo del Usuario (Local-First)"]
        UI["Interfaz React + TypeScript\n(Solo presentación, llama a invoke())"]
        TAURI["Shell Tauri (src-tauri)\nComandos IPC, Keyring, Cola Offline"]
        CORE["Núcleo Rust\n(dominio + aplicacion + infraestructura)"]
        DB_LOCAL[("SQLite Local\ncuentas_claras.db")]
        UI -->|"IPC invoke()"| TAURI
        TAURI --> CORE
        CORE --> DB_LOCAL
    end

    subgraph Servidor["Servidor Central (Desacoplado - INV-16)"]
        API["API REST Axum (server_cc)"]
        DB_SRV[("SQLite Servidor\nserver_cc.db")]
        API --> DB_SRV
    end

    TAURI -->|"reqwest + JWT + Idempotency-Key"| API
```

---

## Nivel 3: Diagrama de Componentes (Núcleo Hexagonal)

```mermaid
flowchart TB
    LIB["tauri-app/src-tauri/lib.rs\n(Adaptador Conductor IPC)"] --> UC["crates/aplicacion\n(Casos de Uso + DTOs)"]
    UC --> DOM["crates/dominio\n(Entidades, Invariantes, EventoLibro, CRDT)"]
    UC --> PORTS["crates/aplicacion/puertos\n(Traits: RepositorioLibro, Reloj, GeneradorId,\nCifradorRespaldo, TransporteSincronizacion)"]
    INFRA["crates/infraestructura\n(RepositorioSqlite, CifradorXChaCha20)"] -.->|"implementa"| PORTS
    ADAPT["tauri-app/src-tauri/adaptadores\n(TransporteCarpeta, TransporteGit)"] -.->|"implementa"| PORTS
```

---

## Diagrama de Secuencia 1: Solicitud / Amistad / Grupo Aceptada -> Libros

```mermaid
sequenceDiagram
    actor U1 as Usuario A
    actor U2 as Usuario B
    participant S as server_cc (Axum)
    U1->>S: POST /amistades (usuario_id B)
    S-->>U1: 201 Solicitud Pendiente
    U2->>S: POST /amistades/{id}/responder (aceptar: true)
    S-->>U2: 200 Amistad Activa
    U1->>S: POST /grupos (crea grupo) & POST /grupos/{id}/miembros
    S-->>U2: 200 Miembro Activo (puede recibir cuotas en su libro)
```

---

## Diagrama de Secuencia 2: Gasto de Grupo -> Balances -> Libro Personal

```mermaid
sequenceDiagram
    actor U as Usuario
    participant T as Tauri (orquestador.rs)
    participant S as server_cc
    participant L as Libro Local (SQLite)

    U->>T: Registrar gasto compartido (con Idempotency-Key)
    T->>S: POST /grupos/{id}/gastos
    S->>S: Calcula division exacta + residuo determinista (INV-07)
    S->>S: Inserta cuotas en usuario_cambios (append-only)
    S-->>T: 201 Gasto + Balances actualizados
    T->>S: GET /cambios?desde=cursor
    S-->>T: Lote de cuotas + nuevo_cursor
    T->>L: Transacción SQLite: GastoDeGrupoAplicado (UUID v5) + cursor
```

---

## Diagrama de Secuencia 3: Sincronización Descentralizada del Libro Personal

```mermaid
sequenceDiagram
    participant D1 as Dispositivo 1
    participant TR as TransporteSincronizacion (Carpeta / Git)
    participant D2 as Dispositivo 2

    D1->>D1: ExportarLibro -> NDJSON -> Cifrar XChaCha20-Poly1305 (.ccbk)
    D1->>TR: Enviar lote cifrado
    D2->>TR: Traer lotes remotos
    D2->>D2: Descifrar con Argon2id + XChaCha20-Poly1305
    D2->>D2: Fusionar CRDT Set-Union + Orden Canónico (timestamp -> disp -> id)
    D2->>D2: Guardar eventos nuevos en SQLite (ON CONFLICT DO NOTHING)
```
