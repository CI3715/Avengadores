// amistadesServicio.ts — Llamadas a Rust para buscar usuarios y manejar amistades (Entrega 6).
// Rust toma el token del llavero y llama al servidor; aquí nunca se ve el token.
// Errores posibles: { campo: "sesion" } si la sesión venció, { campo: "servidor" } sin conexión (RNF-17),
// y los mensajes del servidor como "Usuario no encontrado", "Ya son amigos" o "Ya existe una invitación pendiente".
import { invocar } from "./invocar";
import type { AmistadDto, ListadoAmistadesDto, UsuarioPublicoDto } from "../tipos/amistad";

// Busca por nombre de usuario exacto (no hay búsqueda parcial ni listados de usuarios)
export function buscarUsuario(usuario: string): Promise<UsuarioPublicoDto> {
  return invocar<UsuarioPublicoDto>("buscar_usuario", { usuario });
}

// Amigos e invitaciones pendientes, recibidas y enviadas
export function listarAmistades(): Promise<ListadoAmistadesDto> {
  return invocar<ListadoAmistadesDto>("listar_amistades");
}

// Envía una invitación de amistad; la amistad existe solo cuando la otra persona acepta (INV-10)
export function invitarAmigo(usuarioId: string): Promise<AmistadDto> {
  return invocar<AmistadDto>("invitar_amigo", { payload: { usuario_id: usuarioId } });
}

// Acepta o rechaza una invitación recibida
export function responderInvitacionAmistad(amistadId: string, aceptar: boolean): Promise<AmistadDto> {
  return invocar<AmistadDto>("responder_invitacion_amistad", { payload: { amistad_id: amistadId, aceptar } });
}

// Elimina una amistad; los grupos y gastos que ya comparten no cambian (RF-SOC-06)
export function eliminarAmistad(amistadId: string): Promise<void> {
  return invocar<void>("eliminar_amistad", { payload: { amistad_id: amistadId } });
}
