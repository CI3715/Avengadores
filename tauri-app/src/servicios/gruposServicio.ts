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
  ResultadoRegistroGastoDto,
  VistaPreviaDivisionDto,
  VistaPreviaPayload,
} from "../tipos/grupo";
import type { ConfiguracionGrupoCategoria } from "../tipos/sugerenciasTipos";
import type { ErrorApp } from "../tipos/errores";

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

export async function registrarGasto(payload: RegistrarGastoPayload): Promise<ResultadoRegistroGastoDto> {
  const respuesta = await invocar<ResultadoRegistroGastoDto | { id: string }>("registrar_gasto", { payload });
  if (typeof respuesta === "object" && respuesta !== null) {
    if ("estado" in respuesta) {
      if (respuesta.estado === "en_cola" && typeof respuesta.id === "string" && respuesta.id.trim()) return respuesta;
      if (respuesta.estado === "registrado" && typeof respuesta.gasto?.id === "string" && respuesta.gasto.id.trim()) return respuesta;
    } else if (typeof respuesta.id === "string" && respuesta.id.trim()) {
      return { estado: "registrado", gasto: respuesta };
    }
  }

  throw {
    campo: "respuesta",
    mensaje: "No se pudo confirmar el registro del gasto. Revisa el grupo antes de volver a intentarlo.",
  } satisfies ErrorApp;
}

// Vista previa en vivo de cuánto le toca a cada participante (no guarda nada)
export function previsualizarDivision(payload: VistaPreviaPayload, decimales: number): Promise<VistaPreviaDivisionDto> {
  return invocar<VistaPreviaDivisionDto>("previsualizar_division", { payload, decimales });
}

type RespuestaCategoriaGrupo = ConfiguracionGrupoCategoria | { grupoId: string; categoriaId: string };

function normalizarCategoriaGrupo(respuesta: RespuestaCategoriaGrupo): ConfiguracionGrupoCategoria {
  if ("grupo_id" in respuesta) return respuesta;
  return { grupo_id: respuesta.grupoId, categoria_id: respuesta.categoriaId };
}

// La categoría de las cuotas se guarda en este dispositivo.
export async function obtenerCategoriaGrupo(grupoId: string): Promise<ConfiguracionGrupoCategoria> {
  const respuesta = await invocar<RespuestaCategoriaGrupo>("obtener_categoria_grupo", { grupoId });
  return normalizarCategoriaGrupo(respuesta);
}

// Rust usa la categoría predeterminada si se envía null.
export async function configurarCategoriaGrupo(params: {
  grupoId: string;
  categoriaId: string | null;
}): Promise<ConfiguracionGrupoCategoria> {
  const respuesta = await invocar<RespuestaCategoriaGrupo>("configurar_categoria_grupo", {
    payload: { grupo_id: params.grupoId, categoria_id: params.categoriaId },
  });
  return normalizarCategoriaGrupo(respuesta);
}
