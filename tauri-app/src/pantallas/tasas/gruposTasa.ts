// gruposTasa.ts — Agrupa las tasas por par de monedas Y fuente (ej. "USD → VES · BCV" y "USD → VES · Binance" son grupos distintos):
// en Venezuela cada fuente es una tasa diferente, así que no se comparan entre sí.
// La variación de cada tasa ya la calcula el núcleo contra la anterior de la misma fuente.
// Aquí no se calcula nada de dinero: solo se ordenan y se agrupan las tasas tal como las entrega el núcleo.
import { claveFuente } from "../../utilidades/fuentes";
import type { TasaHistorialDto } from "../../tipos/tasa";

export { claveFuente };

// Un par + fuente con todas sus tasas, de la vigente a la más antigua (orden del núcleo)
export interface GrupoTasas {
  clave: string;    // ej. "USD/VES/bcv"
  origen: string;   // ej. "USD"
  destino: string;  // ej. "VES"
  fuente: string;   // como la escribió el usuario en la tasa más reciente, ej. "BCV"
  tasas: TasaHistorialDto[];
}

// Clave de un grupo, ej. "USD/VES/bcv"
export function claveGrupo(origen: string, destino: string, fuente: string): string {
  return `${origen}/${destino}/${claveFuente(fuente)}`;
}

// Arma los grupos ordenados por fuente y luego por par (orden alfabético, solo para mostrarlos).
// Dentro de cada grupo se respeta el orden del núcleo, así que la primera tasa es la vigente de esa fuente.
export function agruparTasas(tasas: TasaHistorialDto[]): GrupoTasas[] {
  const grupos = new Map<string, GrupoTasas>();

  for (const tasa of tasas) {
    const clave = claveGrupo(tasa.moneda_origen, tasa.moneda_destino, tasa.fuente);
    const grupo = grupos.get(clave);
    if (grupo) {
      grupo.tasas.push(tasa);
    } else {
      grupos.set(clave, {
        clave,
        origen: tasa.moneda_origen,
        destino: tasa.moneda_destino,
        fuente: tasa.fuente.trim(),
        tasas: [tasa],
      });
    }
  }

  return [...grupos.values()].sort(
    (a, b) =>
      claveFuente(a.fuente).localeCompare(claveFuente(b.fuente), "es") ||
      `${a.origen}/${a.destino}`.localeCompare(`${b.origen}/${b.destino}`, "es"),
  );
}
