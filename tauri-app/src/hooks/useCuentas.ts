// useCuentas.ts — Hook de la pantalla "Mis cuentas": carga ResumenCuentasDto (cuentas + subtotales) al montar y expone { cuentas, subtotales, cargando, error, recargar, crearCuenta }. Tras crear una cuenta vuelve a pedir la lista al núcleo.
import { useCallback, useEffect, useState } from "react";
import { crearCuenta as crearCuentaServicio, listarCuentas } from "../servicios/cuentasServicio";
import type { CrearCuentaPayload, CuentaDto, ResumenCuentasDto } from "../tipos/cuenta";
import type { ErrorApp } from "../tipos/errores";

// Valor inicial mientras no llega la respuesta del núcleo
const RESUMEN_VACIO: ResumenCuentasDto = { cuentas: [], subtotales: [] };

export function useCuentas() {
  const [resumen, setResumen] = useState<ResumenCuentasDto>(RESUMEN_VACIO); // cuentas y subtotales por moneda
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<ErrorApp | null>(null);

  // Pide al núcleo la lista actualizada de cuentas
  const recargar = useCallback(async () => {
    setCargando(true);
    setError(null);
    try {
      setResumen(await listarCuentas());
    } catch (e) {
      setError(e as ErrorApp);
    } finally {
      setCargando(false);
    }
  }, []);

  // Carga la lista al abrir la pantalla
  useEffect(() => {
    recargar();
  }, [recargar]);

  /**
   * Crea la cuenta y recarga la lista. Si el núcleo rechaza los datos, lanza el ErrorApp
   * para que el formulario marque el campo; la lista no cambia.
   */
  const crearCuenta = useCallback(
    async (payload: CrearCuentaPayload): Promise<CuentaDto> => {
      const cuenta = await crearCuentaServicio(payload);
      await recargar();
      return cuenta;
    },
    [recargar],
  );

  // Se devuelven cuentas y subtotales por separado para que la pantalla los use directo
  return {
    cuentas: resumen.cuentas,
    subtotales: resumen.subtotales,
    distribucion: resumen.distribucion, // porcentajes para el gráfico; no viene si no hay saldos positivos
    cargando,
    error,
    recargar,
    crearCuenta,
  };
}
