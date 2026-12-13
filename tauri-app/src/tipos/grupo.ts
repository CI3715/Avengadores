// grupo.ts — Interfaces espejo de los datos de grupos, gastos compartidos y balances (Entrega 6, RF-COM-01 a RF-COM-08).
// Vienen de src-tauri: servicios_remotos/grupos.rs (lo que envía el servidor) y vista_grupos.rs (detalle y vista previa
// ya formateados). Los montos llegan como texto listo para mostrar; aquí no se calcula ni se formatea dinero.

export type ReglaDivision = "PARTES_IGUALES" | "PORCENTAJES" | "MONTOS_FIJOS";

// Un grupo de la lista "Mis grupos"
export interface GrupoDto {
  decimales: number;
  id: string;
  nombre: string;
  descripcion: string | null;
  moneda: string;            // código de 3 a 5 letras, ej. "USD"
  actividad: string | null;  // fecha o actividad asociada, ej. "Viaje a Mérida, marzo"
  creado_por: string;        // id del administrador
  creado_en: string;         // formato ISO
}

// Invitación pendiente a un grupo (antes de aceptar no se ven gastos ni balances, RF-COM-02)
export interface InvitacionGrupoDto {
  grupo_id: string;
  nombre_grupo: string;
  moneda: string;
  actividad: string | null;
  invitado_en: string;
}

// Respuesta de invoke('listar_grupos')
export interface ListadoGruposDto {
  grupos: GrupoDto[];
  invitaciones_pendientes: InvitacionGrupoDto[];
  // Entrega 7: true si el servidor no respondió y Rust devolvió la última copia guardada en este dispositivo
  es_copia_local: boolean;
  actualizado_en: string | null; // fecha y hora ISO de esa copia (null si no es copia)
}

// Datos que se envían a invoke('crear_grupo')
export interface CrearGrupoPayload {
  nombre: string;
  descripcion: string | null;
  moneda: string;
  actividad: string | null;
}

// Miembro aceptado del grupo
export interface MiembroGrupoDto {
  usuario_id: string;
  username: string;
  nombre_visible: string;
  es_admin: boolean;
}

// Parte de un participante en un gasto ya registrado
export interface DivisionGastoDto {
  usuario_id: string;
  username: string;
  nombre_visible: string;
  monto_formateado: string;                // ej. "33,34"
  porcentaje_formateado: string | null;    // solo en porcentajes, ej. "33,33"
  incluye_redondeo: boolean;               // true si la parte recibió un ajuste de redondeo
}

// Gasto compartido del grupo
export interface GastoDto {
  id: string;
  concepto: string;
  monto_formateado: string;
  fecha: string; // "AAAA-MM-DD"
  pagado_por_id: string;
  pagado_por_nombre: string;
  regla: ReglaDivision;
  divisiones: DivisionGastoDto[];
}

// Balance de un miembro: positivo le deben, negativo debe (RF-COM-08)
export interface BalanceDto {
  usuario_id: string;
  username: string;
  nombre_visible: string;
  pagado_formateado: string;
  le_corresponde_formateado: string;
  balance_formateado: string;                  // con signo, ej. "+36,66" o "−48,33"
  signo: "positivo" | "negativo" | "cero";
  proporcion_barra: number;                    // 0 a 100, largo de la barra (lo calcula Rust)
}

// Respuesta de invoke('obtener_grupo'); solo para miembros (INV-17)
export interface GrupoDetalleDto {
  grupo: GrupoDto;
  miembros: MiembroGrupoDto[];
  gastos: GastoDto[];
  balances: BalanceDto[];
  total_gastado_formateado: string;
  suma_balances_formateada: string; // cero con la precisión del grupo (INV-08)
  // Entrega 7: true si el servidor no respondió y Rust devolvió la última copia guardada de este grupo.
  // Miembros, gastos y balances son de esa copia, no en tiempo real.
  es_copia_local: boolean;
  actualizado_en: string | null; // fecha y hora ISO de esa copia (null si no es copia)
}

// Participante del formulario "Nuevo gasto": valor = porcentaje o monto fijo con punto decimal (null en partes iguales)
export interface ParticipanteGastoPayload {
  usuario_id: string;
  valor: string | null;
}

// Datos que se envían a invoke('registrar_gasto')
export interface RegistrarGastoPayload {
  grupo_id: string;
  concepto: string;
  monto: string; // con punto decimal, ej. "100.00"
  fecha: string; // "AAAA-MM-DD"
  pagado_por: string;
  regla: ReglaDivision;
  participantes: ParticipanteGastoPayload[];
}

export type ResultadoRegistroGastoDto =
  | { estado: "registrado"; gasto: { id: string } }
  | { estado: "en_cola"; id: string };

// Datos que se envían a invoke('previsualizar_division') (cálculo en Rust, sin servidor)
export interface VistaPreviaPayload {
  monto: string; // vacío si todavía no se escribió un monto válido
  regla: ReglaDivision;
  participantes: { usuario_id: string; username: string; valor: string | null }[];
}

export interface ParteVistaPreviaDto {
  usuario_id: string;
  username: string;
  monto_formateado: string;
  incluye_redondeo: boolean;
}

// Respuesta de invoke('previsualizar_division')
export interface VistaPreviaDivisionDto {
  valida: boolean;
  mensaje: string | null;            // ej. "Los porcentajes suman 95; faltan 5"
  partes: ParteVistaPreviaDto[];     // en orden alfabético de usuario
  total_formateado: string | null;
}
