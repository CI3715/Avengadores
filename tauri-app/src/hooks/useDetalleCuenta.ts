// useDetalleCuenta.ts — Hook de la pantalla de detalle de una cuenta (Entrega 3).
// Carga el saldo y los movimientos de la cuenta y expone { detalle, cargando, error, recargar, registrarMovimiento, corregirMovimiento }.
// Después de registrar o corregir vuelve a pedir el detalle al núcleo: el saldo nunca se calcula en la interfaz (INV-05).
// También se recarga solo cuando la sincronización trae gastos de grupo al libro (Entrega 7).
import { useCallback, useEffect, useState } from "react";
import { obtenerDetalleCuenta } from "../servicios/cuentasServicio";
import { useAlCambiarLibro } from "./useCambiosLibro";
import { useUltimaConsulta } from "./useUltimaConsulta";
import {
  corregirMovimiento as corregirMovimientoServicio,
  registrarMovimiento as registrarMovimientoServicio,
} from "../servicios/movimientosServicio";
import type { DetalleCuentaDto } from "../tipos/cuenta";
import type {
  CorregirMovimientoPayload,
  MovimientoDetalleDto,
  RegistrarMovimientoPayload,
} from "../tipos/movimiento";
import type { ErrorApp } from "../tipos/errores";

export function useDetalleCuenta(cuentaId: string) {
  const [detalle, setDetalle] = useState<DetalleCuentaDto | null>(null);
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<ErrorApp | null>(null);

  // Pide al núcleo el detalle actualizado de la cuenta
  const iniciarConsulta = useUltimaConsulta();
  const recargar = useCallback(async () => {
    const esUltima = iniciarConsulta();
    setCargando(true);
    setError(null);
    try {
      const respuesta = await obtenerDetalleCuenta(cuentaId);
      if (esUltima()) setDetalle(respuesta);
    } catch (e) {
      if (esUltima()) setError(e as ErrorApp);
    } finally {
      if (esUltima()) setCargando(false);
    }
  }, [cuentaId, iniciarConsulta]);

  // Carga el detalle al abrir la pantalla y cada vez que cambia la cuenta elegida
  useEffect(() => {
    setDetalle(null);
    recargar();
  }, [recargar]);

  // Vuelve a pedirlo cuando la sincronización aplicó gastos de grupo, sin vaciar lo que ya se ve
  useAlCambiarLibro(recargar);

  // Anota un gasto o un ingreso y recarga el detalle.
  // Si el núcleo rechaza los datos, lanza el ErrorApp para que el formulario marque el campo.
  const registrarMovimiento = useCallback(
    async (payload: RegistrarMovimientoPayload): Promise<MovimientoDetalleDto> => {
      const movimiento = await registrarMovimientoServicio(payload);
      await recargar();
      return movimiento;
    },
    [recargar],
  );

  // Corrige un movimiento (el núcleo crea el ajuste) y recarga el detalle
  const corregirMovimiento = useCallback(
    async (payload: CorregirMovimientoPayload): Promise<MovimientoDetalleDto> => {
      const movimiento = await corregirMovimientoServicio(payload);
      await recargar();
      return movimiento;
    },
    [recargar],
  );

  return { detalle, cargando, error, recargar, registrarMovimiento, corregirMovimiento };
}
