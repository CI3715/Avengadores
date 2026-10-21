// ping.ts — Interfaz de la respuesta JSON de GET /ping del servidor (Entrega 1).
export interface RespuestaPing {
  estado: string;
  mensaje: string;
  version: string;
  timestamp: string;
}
