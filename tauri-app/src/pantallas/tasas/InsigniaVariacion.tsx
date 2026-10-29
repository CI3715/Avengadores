// InsigniaVariacion.tsx — Insignia "▲ +17,00 (1,95 %)" con la variación de una tasa respecto a la anterior del mismo par.
// El cálculo lo debe hacer el núcleo: mientras backend no envíe variacion_formateada, no se muestra nada.
import type { TasaHistorialDto } from "../../tipos/tasa";

interface InsigniaVariacionProps {
  tasa: TasaHistorialDto;
}

function InsigniaVariacion({ tasa }: InsigniaVariacionProps) {
  // Sin dato del núcleo no se muestra (la interfaz no calcula diferencias de dinero)
  if (!tasa.variacion_formateada) return null;

  // Naranja con ▲ si subió, azul con ▼ si bajó
  const sube = tasa.variacion_sube ?? true;
  return (
    <span className={sube ? "insignia insignia--sube" : "insignia insignia--baja"}>
      {sube ? "▲" : "▼"} {tasa.variacion_formateada}
    </span>
  );
}

export default InsigniaVariacion
