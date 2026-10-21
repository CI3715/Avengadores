// cuentasServicio.ts — Llamadas al núcleo relacionadas con cuentas: listar_cuentas y crear_cuenta. Todo es local (SQLite en el dispositivo); ninguna función hace peticiones HTTP (RNF-03, INV-16).
import { invocar } from "./invocar";
import type { CrearCuentaPayload, CuentaDto, ResumenCuentasDto } from "../tipos/cuenta";

export function listarCuentas(): Promise<ResumenCuentasDto> {
  return invocar<ResumenCuentasDto>("listar_cuentas");
}

/** Las validaciones (nombre, duplicados, moneda, saldo) las hace el núcleo; si fallan, rechaza con un ErrorApp. */
export function crearCuenta(payload: CrearCuentaPayload): Promise<CuentaDto> {
  return invocar<CuentaDto>("crear_cuenta", { payload });
}
