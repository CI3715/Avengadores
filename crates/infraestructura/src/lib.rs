pub mod cripto;
pub mod memoria;
pub mod sistema;
pub mod sqlite;
pub mod transporte;

pub use rusqlite;

pub use cripto::{
    cifrar_payload, derivar_clave_argon2id, desempaquetar_archivo_cifrado, descifrar_payload,
    empaquetar_archivo_cifrado, CifradorXChaCha20, ParametrosKdf, HEADER_LEN, MAGIC_BYTES,
    MSG_ERROR_CIFRADO, VERSION_SOPORTADA,
};
pub use memoria::RepositorioEnMemoria;
pub use sistema::{GeneradorIdUuid, RelojSistema};
pub use sqlite::RepositorioSqlite;
pub use transporte::TransporteEnMemoria;
