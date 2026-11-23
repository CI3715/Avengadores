// sincronizacionServicio.ts — Llamadas a Rust de la Entrega 7 (RF-COM-10, RNF-17, ESC-09): sincronizar, elegir la cuenta de cada grupo,
// partes pendientes de aplicar y la cola de gastos de grupo registrados sin conexión.
// Rust guarda en este dispositivo la cuenta de cada grupo, el cursor, las partes pendientes y la cola; al servidor solo le llegan
// los datos del gasto de grupo y la clave de idempotencia, nunca cuentas, saldos ni tasas (INV-16).
// Errores: { campo: "sesion" } si la sesión venció, { campo: "servidor" } sin conexión, { campo: "cuenta_id" } si la cuenta no sirve.
import { invocar } from "./invocar";
import type { CuentaDto } from "../tipos/cuenta";
import type {
  EstadoSincronizacionDto,
  GastoEnColaDto,
  GastoGrupoOfflinePayload,
  PartePendienteDto,
  ResultadoSincronizacionDto,
} from "../tipos/sincronizacion";

// ---------- Sincronización ----------

// Envía la cola de gastos sin conexión y trae las partes nuevas desde el último cursor
export function sincronizarAhora(): Promise<ResultadoSincronizacionDto> {
  return invocar<ResultadoSincronizacionDto>("sincronizar_ahora");
}

// Última sincronización exitosa y contadores, sin llamar al servidor
export function obtenerEstadoSincronizacion(): Promise<EstadoSincronizacionDto> {
  return invocar<EstadoSincronizacionDto>("obtener_estado_sincronizacion");
}

// Solo para la demostración: vuelve el cursor a 0 sin tocar el libro, para mostrar que releer no duplica nada
export function reiniciarCursorSincronizacion(): Promise<void> {
  return invocar<void>("reiniciar_cursor_sincronizacion");
}

// ---------- Cuenta de cada grupo ----------

// Cuentas que sirven para un grupo: activas y en la moneda del grupo (el filtro lo hace Rust)
export function cuentasParaGrupo(moneda: string): Promise<CuentaDto[]> {
  return invocar<CuentaDto[]>("cuentas_para_grupo", { moneda });
}

// Cuenta elegida para un grupo en este dispositivo (null si todavía no se eligió)
export function obtenerCuentaGrupo(grupoId: string): Promise<string | null> {
  return invocar<string | null>("obtener_cuenta_grupo", { grupoId });
}

// Elige o cambia la cuenta del grupo. Devuelve cuántas partes pendientes se aplicaron en ese momento.
// El cambio solo afecta a las partes que lleguen desde ahora; lo ya aplicado se queda en su cuenta.
export function asociarCuentaGrupo(grupoId: string, cuentaId: string): Promise<number> {
  return invocar<number>("asociar_cuenta_grupo", { grupoId, cuentaId });
}

// ---------- Partes pendientes de aplicar ----------

export function listarPartesPendientes(): Promise<PartePendienteDto[]> {
  return invocar<PartePendienteDto[]>("listar_partes_pendientes");
}

// ---------- Cola de gastos de grupo sin conexión ----------

// Guarda el gasto en la cola local; Rust crea la clave de idempotencia una sola vez y la devuelve
export function registrarGastoGrupoOffline(grupoId: string, payload: GastoGrupoOfflinePayload): Promise<string> {
  return invocar<string>("registrar_gasto_grupo_offline", { grupoId, payload });
}

// Gastos en cola: pendientes de envío y los que el servidor rechazó
export function listarColaOffline(): Promise<GastoEnColaDto[]> {
  return invocar<GastoEnColaDto[]>("listar_cola_offline");
}

// Quita de la lista un gasto que el servidor rechazó; no toca ningún gasto aceptado ni el libro
export function descartarGastoFallido(id: string): Promise<void> {
  return invocar<void>("descartar_gasto_fallido", { id });
}
