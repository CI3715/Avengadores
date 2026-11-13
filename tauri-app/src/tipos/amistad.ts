// amistad.ts — Interfaces espejo de los datos de directorio y amistades (Entrega 6, RF-SOC-04, RF-SOC-05, RF-SOC-06).
// Vienen de src-tauri/src/servicios_remotos/cliente.rs, que a su vez los recibe de server_cc.
// Lo compartido vive en el servidor; ningún dato del libro personal viaja en estas peticiones (INV-16).

// Usuario encontrado por nombre de usuario exacto. Nunca trae el correo (RF-SOC-04)
export interface UsuarioPublicoDto {
  id: string;
  username: string;
  nombre_visible: string;
}

// Amigo confirmado (la invitación fue aceptada, INV-10)
export interface AmigoDto {
  amistad_id: string; // se usa para eliminar la amistad
  usuario_id: string;
  username: string;
  nombre_visible: string;
  desde: string;      // fecha y hora en que se aceptó (formato ISO)
}

// Invitación pendiente, recibida o enviada
export interface InvitacionAmistadDto {
  amistad_id: string; // se usa para aceptar o rechazar
  usuario_id: string; // la otra persona
  username: string;
  nombre_visible: string;
  fecha: string;      // fecha y hora de la invitación (formato ISO)
}

// Respuesta de invoke('listar_amistades')
export interface ListadoAmistadesDto {
  amigos: AmigoDto[];
  invitaciones_recibidas: InvitacionAmistadDto[];
  invitaciones_enviadas: InvitacionAmistadDto[];
}

// Estado de una invitación después de crearla o responderla
export interface AmistadDto {
  id: string;
  usuario_emisor_id: string;
  usuario_receptor_id: string;
  estado: string; // "PENDIENTE", "ACEPTADA" o "RECHAZADA"
  creado_en: string;
  respondido_en: string | null;
}
