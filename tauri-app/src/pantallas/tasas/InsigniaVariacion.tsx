// InsigniaVariacion.tsx — Insignia "▲ +17,00" con la diferencia de una tasa respecto a la anterior del mismo par.
// La variación la calcula el núcleo (variacion_formateada). La primera tasa de un par no tiene anterior: no se muestra nada.
// Por decisión de diseño se muestra solo la diferencia, sin el porcentaje.
import type { TasaHistorialDto } from "../../tipos/tasa";

interface InsigniaVariacionProps {
  tasa: TasaHistorialDto;
}

// El núcleo envía la variación como "+17,00 (1,95 %)": se deja solo la diferencia ("+17,00"),
// quitando el porcentaje entre paréntesis del final. No se calcula nada, solo se recorta el texto.
function soloDiferencia(variacion: string): string {
  return variacion.replace(/\s*\([^)]*%\)\s*$/, "");
}

function InsigniaVariacion({ tasa }: InsigniaVariacionProps) {
  // Sin dato del núcleo no se muestra (la interfaz no calcula diferencias de dinero)
  if (!tasa.variacion_formateada) return null;

  // Naranja con ▲ si subió, azul con ▼ si bajó
  const sube = tasa.variacion_sube ?? true;
  return (
    <span className={sube ? "insignia insignia--sube" : "insignia insignia--baja"}>
      {sube ? "▲" : "▼"} {soloDiferencia(tasa.variacion_formateada)}
    </span>
  );
}

export default InsigniaVariacion
