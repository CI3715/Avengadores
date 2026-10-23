// SelectorTipoMovimiento.tsx — Selector Gasto / Ingreso con dos tarjetas que se comportan como botones de opción. Solo presenta y avisa la opción elegida.
// Usa los estilos compartidos .selector-tipo de componentes/comunes/comunes.css.
import Icono from "../../componentes/comunes/Icono";
import type { TipoMovimiento } from "../../tipos/movimiento";

// Opciones en el orden en que se muestran
const OPCIONES: { valor: TipoMovimiento; etiqueta: string; icono: "gasto" | "ingreso" }[] = [
  { valor: "Gasto", etiqueta: "Gasto", icono: "gasto" },
  { valor: "Ingreso", etiqueta: "Ingreso", icono: "ingreso" },
];

interface SelectorTipoMovimientoProps {
  valor: TipoMovimiento;
  onCambiar: (tipo: TipoMovimiento) => void;
  deshabilitado?: boolean;
}

function SelectorTipoMovimiento({ valor, onCambiar, deshabilitado }: SelectorTipoMovimientoProps) {
  return (
    <div className="selector-tipo" role="radiogroup" aria-label="Tipo de movimiento">
      {OPCIONES.map((opcion) => {
        const elegido = opcion.valor === valor;
        return (
          <button
            key={opcion.valor}
            type="button"
            role="radio"
            aria-checked={elegido}
            // La opción elegida lleva una clase extra que la resalta
            className={elegido ? "selector-tipo-opcion selector-tipo-opcion--elegida" : "selector-tipo-opcion"}
            onClick={() => onCambiar(opcion.valor)}
            disabled={deshabilitado}
          >
            <Icono nombre={opcion.icono} tamano={20} />
            <span>{opcion.etiqueta}</span>
          </button>
        );
      })}
    </div>
  );
}

export default SelectorTipoMovimiento
