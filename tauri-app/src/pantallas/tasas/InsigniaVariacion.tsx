// InsigniaVariacion.tsx — Insignia "▲ +17,00" con la diferencia de una tasa respecto a la anterior del mismo par.
// La variación la calcula el núcleo (variacion_formateada). La primera tasa de un par no tiene anterior: no se muestra nada.
// Por decisión de diseño se muestra solo la diferencia, sin el porcentaje.
import type { TasaHistorialDto } from "../../tipos/tasa";

interface InsigniaVariacionProps {
  tasa: TasaHistorialDto;
  mostrarSinDato?: boolean;
}

function InsigniaVariacion({ tasa, mostrarSinDato = false }: InsigniaVariacionProps) {
  // La respuesta con el texto combinado incluye la diferencia y el porcentaje.
  const diferencia = tasa.variacion_diferencia_formateada ?? tasa.variacion_formateada?.replace(/\s*\([^)]*%\)\s*$/, "");
  if (!diferencia) return mostrarSinDato ? <span className="tabla-tasas-sin-dato">—</span> : null;

  // Naranja con ▲ si subió, azul con ▼ si bajó
  const sube = tasa.variacion_sube ?? true;
  return (
    <span className={sube ? "insignia insignia--sube" : "insignia insignia--baja"}>
      {sube ? "▲" : "▼"} {diferencia}
    </span>
  );
}

export default InsigniaVariacion
