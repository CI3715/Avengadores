// movimientosServicio.ts — Llamadas al núcleo para anotar y corregir movimientos (Entrega 3). Todo queda guardado en el dispositivo.
// No existe ni debe existir una función para editar o eliminar movimientos (INV-04): los errores se arreglan con un ajuste.
import { invocar } from "./invocar";
import type {
  CorregirMovimientoPayload,
  MovimientoDetalleDto,
  RegistrarMovimientoPayload,
} from "../tipos/movimiento";
import type { ErrorApp } from "../tipos/errores";

interface VistaPreviaMovimiento {
  deja_saldo_negativo: boolean;
}

let vistaPreviaDisponible = true;

export async function previsualizarMovimiento(payload: RegistrarMovimientoPayload): Promise<VistaPreviaMovimiento | null> {
  if (!vistaPreviaDisponible) return null;
  try {
    return await invocar<VistaPreviaMovimiento>("previsualizar_movimiento", { payload }, { registrarDetalleError: false });
  } catch (e) {
    const error = e as ErrorApp;
    if (error.campo === null && error.mensaje === "Command previsualizar_movimiento not found") {
      vistaPreviaDisponible = false;
      return null;
    }
    throw e;
  }
}

// Anota un gasto o un ingreso. Si los datos no son válidos, el núcleo lo rechaza con un ErrorApp
export function registrarMovimiento(payload: RegistrarMovimientoPayload): Promise<MovimientoDetalleDto> {
  return invocar<MovimientoDetalleDto>("registrar_movimiento", { payload });
}

// Corrige un movimiento indicando su monto correcto; el núcleo crea el ajuste por la diferencia (RF-LIB-06)
export function corregirMovimiento(payload: CorregirMovimientoPayload): Promise<MovimientoDetalleDto> {
  return invocar<MovimientoDetalleDto>("corregir_movimiento", { payload });
}
