// sesion.ts — Interfaces espejo de los datos de registro e inicio de sesión (Entrega 5, RF-SOC-01, RF-SOC-02).
// Vienen de src-tauri/src/lib.rs (UsuarioDto, SesionActivaDto) y de servicios_remotos/cliente.rs (RegistroPayload, LoginPayload).
// El token de la sesión nunca llega aquí: se guarda en el llavero del sistema y solo lo usa Rust.
// Ningún dato financiero (cuentas, movimientos, saldos, tasas) viaja al servidor (INV-16).

// Datos que se envían a invoke('registrar_usuario')
export interface RegistroPayload {
  nombre_de_usuario: string; // 3 a 30 caracteres: minúsculas, números, punto o guion bajo
  nombre_visible: string;    // el que verán los amigos
  correo: string;
  contrasena: string;        // al menos 10 caracteres; nunca se guarda en la app
}

// Datos que se envían a invoke('iniciar_sesion')
export interface InicioSesionPayload {
  correo: string;
  contrasena: string;
}

// Usuario recién creado, respuesta de invoke('registrar_usuario')
export interface UsuarioRegistradoDto {
  id: string;
  nombre_de_usuario: string;
  nombre_visible: string;
  correo: string;
  creado_en: string; // fecha y hora de alta (formato ISO)
}

// Sesión activa: respuesta de invoke('iniciar_sesion') y de invoke('obtener_sesion_activa')
export interface SesionActivaDto {
  nombre_visible: string;
  nombre_de_usuario: string;
  correo: string;
  creado_en: string; // fecha y hora de alta (formato ISO)
  expira_en: string; // vencimiento del token; vacío cuando la sesión se recupera al abrir la app
}
