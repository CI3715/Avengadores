use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct RegistroRequestDto {
    pub nombre_de_usuario: String,
    pub nombre_visible: String,
    pub correo: String,
    pub contrasena: String,
}

#[derive(Deserialize)]
pub struct LoginRequestDto {
    pub correo: String,
    pub contrasena: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UsuarioRespuestaDto {
    pub id: String,
    pub nombre_de_usuario: String,
    pub nombre_visible: String,
    pub correo: String,
    pub creado_en: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRespuestaDto {
    pub token: String,
    pub expira_en: String,
    pub usuario: UsuarioRespuestaDto,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorRespuestaDto {
    pub codigo: String,
    pub mensaje: String,
    pub campo: Option<String>,
}

impl From<crate::db::UsuarioDb> for UsuarioRespuestaDto {
    fn from(usuario: crate::db::UsuarioDb) -> Self {
        Self {
            id: usuario.id,
            nombre_de_usuario: usuario.username,
            nombre_visible: usuario.nombre_visible,
            correo: usuario.correo_original,
            creado_en: usuario.creado_en,
        }
    }
}
