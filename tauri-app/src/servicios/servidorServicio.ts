import { invocar } from "./invocar";
import type { ResultadoPing } from "../tipos/ping";

export function hacerPing(): Promise<ResultadoPing> {
  return invocar<ResultadoPing>("ping_servidor");
}
