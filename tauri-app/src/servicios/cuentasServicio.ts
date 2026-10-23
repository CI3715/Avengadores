// cuentasServicio.ts — Llamadas al núcleo relacionadas con cuentas: listar_cuentas, crear_cuenta y obtener_detalle_cuenta. Todo es local (SQLite en el dispositivo); ninguna función hace peticiones HTTP (RNF-03, INV-16).
import { invocar } from "./invocar";
import type { CrearCuentaPayload, CuentaDto, DetalleCuentaDto, ResumenCuentasDto } from "../tipos/cuenta";

// Pide al núcleo todas las cuentas con sus subtotales por moneda
export function listarCuentas(): Promise<ResumenCuentasDto> {
  return invocar<ResumenCuentasDto>("listar_cuentas");
}

/** Las validaciones (nombre, duplicados, moneda, saldo) las hace el núcleo; si fallan, rechaza con un ErrorApp. */
export function crearCuenta(payload: CrearCuentaPayload): Promise<CuentaDto> {
  return invocar<CuentaDto>("crear_cuenta", { payload });
}

// Pide al núcleo el saldo actual y los movimientos de una cuenta.
// Tauri convierte el nombre del argumento: en Rust es cuenta_id, aquí se envía como cuentaId.
export function obtenerDetalleCuenta(cuentaId: string): Promise<DetalleCuentaDto> {
  return invocar<DetalleCuentaDto>("obtener_detalle_cuenta", { cuentaId });
}
