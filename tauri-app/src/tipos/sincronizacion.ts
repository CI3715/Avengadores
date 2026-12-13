// sincronizacion.ts — Interfaces de la Entrega 7: traer al libro personal la parte de cada gasto de grupo (RF-COM-10)
// y enviar los gastos de grupo registrados sin conexión (RNF-17, ESC-09).
// Siguen el contrato acordado con el back (comandos de src-tauri/src/lib.rs y src-tauri/src/sincronizacion/).
// La cuenta elegida para cada grupo, el cursor y las partes pendientes viven solo en este dispositivo (INV-16).
import type { ParticipanteGastoPayload, ReglaDivision } from "./grupo";

// Respuesta de invoke('sincronizar_ahora')
export interface ResultadoSincronizacionDto {
  gastos_despachados_offline: number; // gastos de la cola que el servidor aceptó
  descartados: number;                // gastos de la cola que el servidor rechazó (quedan en "No se pudo enviar")
  eventos_procesados: number;         // partes recibidas del servidor en esta sincronización
  movimientos_nuevos: number;         // partes que se aplicaron por primera vez en el libro
  duplicados_ignorados: number;       // partes que ya estaban en el libro y no se volvieron a aplicar
  partes_pendientes: number;          // partes recibidas que esperan que elijas una cuenta
  nuevo_cursor: number;
  ultima_sincronizacion: string;      // fecha y hora ISO de esta sincronización exitosa
}

// Respuesta de invoke('obtener_estado_sincronizacion'): lo que muestran la cabecera y la pantalla "Sincronización"
export interface EstadoSincronizacionDto {
  ultima_sincronizacion: string | null; // null si nunca se sincronizó en este dispositivo
  cursor: number;                       // hasta dónde se leyeron los cambios del servidor (0 si nunca)
  movimientos_aplicados: number;        // gastos de grupo que ya están en tu libro personal
  partes_pendientes: number;
  gastos_en_cola: number;
  gastos_rechazados: number;
}

// Parte de un gasto de grupo que ya llegó pero todavía no tiene cuenta donde aplicarse ("Pendiente de aplicar")
export interface PartePendienteDto {
  id: string;
  grupo_id: string;
  nombre_grupo: string;
  concepto: string;          // concepto del gasto, ej. "Hotel"
  fecha: string;             // fecha del gasto, "AAAA-MM-DD"
  moneda: string;            // moneda del grupo, ej. "USD"
  monto_formateado: string;  // tu parte, ej. "33,33"
  incluye_redondeo: boolean; // true si la parte recibió un ajuste de redondeo
}

// Gasto de grupo guardado sin conexión: "Pendiente de envío" o, si el servidor lo rechazó, "No se pudo enviar"
export type EstadoGastoEnCola = "PENDIENTE" | "FALLIDO";

// Respuesta de invoke('listar_cola_offline')
export interface GastoEnColaDto {
  id: string;
  grupo_id: string;
  nombre_grupo: string;
  concepto: string;
  fecha: string;            // "AAAA-MM-DD"
  moneda: string;
  monto_formateado: string; // monto total del gasto, ej. "60,00"
  estado: EstadoGastoEnCola;
  error_mensaje: string | null; // motivo del rechazo, solo si estado es "FALLIDO"
}

// Datos que se envían a invoke('registrar_gasto_grupo_offline'): los mismos del gasto de la Entrega 6.
// nombre_grupo y moneda son solo para mostrar la cola; Rust no se los envía al servidor.
export interface GastoGrupoOfflinePayload {
  concepto: string;
  monto: string; // con punto decimal, ej. "60.00"
  fecha: string; // "AAAA-MM-DD"
  pagado_por: string;
  regla: ReglaDivision;
  participantes: ParticipanteGastoPayload[];
  nombre_grupo: string;
  moneda: string;
}
