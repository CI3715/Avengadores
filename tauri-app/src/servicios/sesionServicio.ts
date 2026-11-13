// sesionServicio.ts — Llamadas a Rust para registrarse, iniciar sesión, recuperar la sesión guardada y cerrarla (Entrega 5).
// Rust es quien habla con el servidor central y guarda el token en el llavero del sistema; aquí nunca se ve el token.
// Si el servidor está apagado, Rust responde con { campo: "servidor", mensaje } (RNF-17); si el token venció, con { campo: "sesion" }.
import { invocar } from "./invocar";
import type {
  InicioSesionPayload,
  RegistroPayload,
  SesionActivaDto,
  UsuarioRegistradoDto,
} from "../tipos/sesion";

// Crea el usuario en el servidor (POST /usuarios). Si un dato no es válido o ya existe, lanza el error con su campo
export function registrarUsuario(payload: RegistroPayload): Promise<UsuarioRegistradoDto> {
  return invocar<UsuarioRegistradoDto>("registrar_usuario", { payload });
}

// Inicia sesión (POST /sesiones). Rust guarda el token en el llavero y devuelve los datos del usuario
export function iniciarSesion(payload: InicioSesionPayload): Promise<SesionActivaDto> {
  return invocar<SesionActivaDto>("iniciar_sesion", { payload });
}

// Revisa si hay una sesión guardada y si sigue vigente (GET /usuarios/yo). Devuelve null si no hay ninguna guardada
export function obtenerSesionActiva(): Promise<SesionActivaDto | null> {
  return invocar<SesionActivaDto | null>("obtener_sesion_activa");
}

// Cierra la sesión: Rust borra el token del llavero del sistema
export function cerrarSesion(): Promise<void> {
  return invocar<void>("cerrar_sesion");
}
