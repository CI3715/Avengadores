// gruposServicio.ts — Llamadas a Rust para grupos, miembros, gastos compartidos y la vista previa de la división (Entrega 6).
// Rust toma el token del llavero y llama al servidor; la vista previa la calcula Rust sin servidor y con decimales exactos.
// Errores posibles: { campo: "sesion" } si venció, { campo: "servidor" } sin conexión, { campo: "no_encontrado" } si el grupo
// no existe o no eres miembro (misma respuesta en ambos casos, ESC-08) y los mensajes del servidor (403, 409, 400).
import { invocar } from "./invocar";
import type {
  CrearGrupoPayload,
  GrupoDetalleDto,
  GrupoDto,
  ListadoGruposDto,
  RegistrarGastoPayload,
  VistaPreviaDivisionDto,
  VistaPreviaPayload,
} from "../tipos/grupo";

// Mis grupos y las invitaciones pendientes
export function listarGrupos(): Promise<ListadoGruposDto> {
  return invocar<ListadoGruposDto>("listar_grupos");
}

// Crea un grupo; quien lo crea queda como administrador (RF-COM-01)
export function crearGrupo(payload: CrearGrupoPayload): Promise<GrupoDto> {
  return invocar<GrupoDto>("crear_grupo", { payload });
}

// El administrador invita a un amigo (RF-COM-02)
export function invitarMiembroGrupo(grupoId: string, usuarioId: string): Promise<unknown> {
  return invocar("invitar_miembro_grupo", { payload: { grupo_id: grupoId, usuario_id: usuarioId } });
}

// El invitado acepta o rechaza entrar al grupo
export function responderInvitacionGrupo(grupoId: string, aceptar: boolean): Promise<unknown> {
  return invocar("responder_invitacion_grupo", { payload: { grupo_id: grupoId, aceptar } });
}

// Miembros, gastos y balances del grupo, ya listos para mostrar
export function obtenerGrupo(grupoId: string): Promise<GrupoDetalleDto> {
  return invocar<GrupoDetalleDto>("obtener_grupo", { payload: { grupo_id: grupoId } });
}

// Registra un gasto; el servidor vuelve a validar y calcula la división que se guarda.
// La pantalla no usa la respuesta: después vuelve a pedir el grupo para ver gastos y balances al día
export function registrarGasto(payload: RegistrarGastoPayload): Promise<unknown> {
  return invocar("registrar_gasto", { payload });
}

// Vista previa en vivo de cuánto le toca a cada participante (no guarda nada)
export function previsualizarDivision(payload: VistaPreviaPayload): Promise<VistaPreviaDivisionDto> {
  return invocar<VistaPreviaDivisionDto>("previsualizar_division", { payload });
}
