// tasasServicio.ts — Llamadas al núcleo para las tasas de cambio (Entrega 4): registrar, eliminar y listar el historial.
// Las tasas son personales: se guardan solo en el dispositivo y nunca se envían al servidor (INV-16, RNF-01).
import { invocar } from "./invocar";
import type { RegistrarTasaPayload, TasaDto, TasaHistorialDto } from "../tipos/tasa";

// Registra una tasa. Si falta la fecha o la fuente, el valor no es positivo o las monedas son iguales, el núcleo la rechaza
export function registrarTasa(payload: RegistrarTasaPayload): Promise<TasaDto> {
  return invocar<TasaDto>("registrar_tasa", { payload });
}

// Elimina una tasa registrada por error. En el libro queda como un evento nuevo (TasaEliminada), no se borra nada
export function eliminarTasa(tasaId: string): Promise<void> {
  return invocar<void>("eliminar_tasa", { payload: { tasa_id: tasaId } });
}

// Lista el historial de tasas, de la vigente a la más antigua, incluidas las eliminadas (marcadas).
// Con par, ej. "USD/VES", solo las de ese par en cualquier sentido
export function listarTasas(par?: string): Promise<TasaHistorialDto[]> {
  return invocar<TasaHistorialDto[]>("listar_historial_tasas", { par: par ?? null });
}
