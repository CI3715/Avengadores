// FiltroOpciones.tsx — Fila de botones redondeados para elegir una opción (ej. "Todas", "VES", "USD", "USDT").
// La opción elegida se resalta. Solo presenta y avisa la elección; no filtra nada por sí mismo.
import "./comunes.css";

interface Opcion {
  valor: string;    // lo que se avisa al elegir, ej. "USD"
  etiqueta: string; // lo que se muestra, ej. "USD" o "Todas"
}

interface FiltroOpcionesProps {
  opciones: Opcion[];
  valor: string;                       // opción elegida actualmente
  onCambiar: (valor: string) => void;  // avisa la opción elegida
  etiquetaAccesible: string;           // descripción para lectores de pantalla, ej. "Filtrar por moneda"
}

function FiltroOpciones({ opciones, valor, onCambiar, etiquetaAccesible }: FiltroOpcionesProps) {
  return (
    <div className="filtro-opciones" role="radiogroup" aria-label={etiquetaAccesible}>
      {opciones.map((opcion) => {
        const elegida = opcion.valor === valor;
        return (
          <button
            key={opcion.valor}
            type="button"
            role="radio"
            aria-checked={elegida}
            // La opción elegida lleva una clase extra que la resalta
            className={elegida ? "filtro-opcion filtro-opcion--elegida" : "filtro-opcion"}
            onClick={() => onCambiar(opcion.valor)}
          >
            {opcion.etiqueta}
          </button>
        );
      })}
    </div>
  );
}

export default FiltroOpciones
