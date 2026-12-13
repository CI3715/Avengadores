import { invocar } from "./invocar";
import type { ResultadoPing } from "../tipos/ping";

export function hacerPing(): Promise<ResultadoPing> {
  return invocar<ResultadoPing>("ping_servidor");
}

export function obtenerUrlServidor(): Promise<string> {
  return invocar<string>("obtener_url_servidor");
}

export function configurarUrlServidor(url: string): Promise<string> {
  return invocar<string>("configurar_url_servidor", { url }, { registrarDetalleError: false });
}
