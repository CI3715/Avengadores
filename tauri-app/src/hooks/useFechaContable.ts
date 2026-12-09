// useFechaContable.ts — Sincroniza el "hoy" y "mes actual" del frontend con la fecha contable local de Rust.
// Se actualiza automáticamente al enfocar la ventana o cambiar de día sin sobrescribir fechas editadas por el usuario.
import { useEffect, useState } from "react";
import { obtenerFechaContable } from "../servicios/patrimonioServicio";
import { fechaDeHoy } from "../utilidades/fechas";

export function useFechaContable() {
  const [fechaContable, setFechaContable] = useState(fechaDeHoy);

  useEffect(() => {
    let activo = true;

    async function sincronizar() {
      try {
        const fecha = await obtenerFechaContable();
        if (activo && /^\d{4}-\d{2}-\d{2}$/.test(fecha)) {
          setFechaContable(fecha);
        }
      } catch {
        if (activo) setFechaContable(fechaDeHoy());
      }
    }

    sincronizar();
    const reloj = window.setInterval(sincronizar, 60_000);
    window.addEventListener("focus", sincronizar);
    return () => {
      activo = false;
      window.clearInterval(reloj);
      window.removeEventListener("focus", sincronizar);
    };
  }, []);

  return {
    fechaContable,
    mesContable: fechaContable.slice(0, 7),
  };
}
