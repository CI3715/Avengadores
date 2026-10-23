// ping.ts — Interfaz de la respuesta JSON de GET /ping del servidor (Entrega 1).
export interface RespuestaPing {
  estado: string;    // "ok" si el servidor está activo
  mensaje: string;   // ej. "Servidor Cuentas Claras activo"
  version: string;   // versión del servidor, ej. "0.1.0"
  timestamp: string; // momento de la respuesta (formato ISO)
}
