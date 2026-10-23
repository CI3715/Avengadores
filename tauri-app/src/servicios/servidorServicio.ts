// servidorServicio.ts — Única comunicación de la interfaz con el servidor HTTP (hoy solo GET /ping). Según la Entrega 1 debería migrar a invoke('ping_servidor') para que la petición la haga Rust; nunca enviar aquí datos del libro personal (INV-16).
import axios from "axios";
import type { RespuestaPing } from "../tipos/ping";

// Hace GET /ping al servidor; la respuesta y los errores los maneja el hook usePing
export function hacerPing(url: string) {
  return axios.get<RespuestaPing>(url);
}
