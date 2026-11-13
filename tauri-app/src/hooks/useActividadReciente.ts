// useActividadReciente.ts — Hook de la tarjeta "Actividad reciente" de Mis cuentas: los últimos gastos e ingresos de todas las cuentas.
// Expone { movimientos, cargando, error }. Se vuelve a pedir cada vez que cambia la lista de cuentas (por ejemplo, tras registrar un movimiento).
// DEUDA TÉCNICA: el núcleo todavía no tiene un comando que entregue los últimos movimientos de todas las cuentas
// (propuesta: listar_movimientos_recientes { limite }). Mientras tanto se pide el detalle de cada cuenta y aquí solo se ordenan por fecha;
// no se calcula ningún monto.
import { useEffect, useState } from "react";
import { obtenerDetalleCuenta } from "../servicios/cuentasServicio";
import type { CuentaDto } from "../tipos/cuenta";
import type { MovimientoDetalleDto } from "../tipos/movimiento";
import type { ErrorApp } from "../tipos/errores";

// Un movimiento junto con el nombre de su cuenta, para mostrar de dónde es
export interface MovimientoReciente {
  movimiento: MovimientoDetalleDto;
  cuentaNombre: string;
}

// Ordena del más reciente al más antiguo: primero por la fecha del movimiento y, si es la misma, por cuándo se anotó
function masRecientePrimero(a: MovimientoReciente, b: MovimientoReciente): number {
  if (a.movimiento.fecha !== b.movimiento.fecha) return a.movimiento.fecha < b.movimiento.fecha ? 1 : -1;
  if (a.movimiento.fecha_registro !== b.movimiento.fecha_registro) {
    return a.movimiento.fecha_registro < b.movimiento.fecha_registro ? 1 : -1;
  }
  return 0;
}

// cuentas: las de Mis cuentas; limite: cuántos movimientos mostrar
export function useActividadReciente(cuentas: CuentaDto[], limite = 5) {
  const [movimientos, setMovimientos] = useState<MovimientoReciente[]>([]);
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<ErrorApp | null>(null);

  useEffect(() => {
    // Evita guardar la respuesta si la pantalla ya se cerró o las cuentas cambiaron mientras tanto
    let activo = true;

    if (cuentas.length === 0) {
      setMovimientos([]);
      setCargando(false);
      return;
    }

    setCargando(true);
    setError(null);
    Promise.all(cuentas.map((cuenta) => obtenerDetalleCuenta(cuenta.id)))
      .then((detalles) => {
        if (!activo) return;
        // Solo gastos e ingresos: los ajustes se ven como la marca "Corregido" del movimiento original
        const todos = detalles.flatMap((detalle) =>
          detalle.movimientos
            .filter((m) => m.tipo !== "Ajuste")
            .map((movimiento) => ({ movimiento, cuentaNombre: detalle.nombre })),
        );
        setMovimientos(todos.sort(masRecientePrimero).slice(0, limite));
      })
      .catch((e) => {
        if (activo) setError(e as ErrorApp);
      })
      .finally(() => {
        if (activo) setCargando(false);
      });

    return () => {
      activo = false;
    };
  }, [cuentas, limite]);

  return { movimientos, cargando, error };
}
