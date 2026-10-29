// FiltroDesplegable.tsx — Filtro desplegable con forma de botón redondeado blanco (ej. "Todas las monedas ▾").
// Sirve cuando hay muchas opciones (como las monedas, que pueden crecer con las monedas propias).
// Es un <select> del sistema con otro aspecto: funciona con teclado y lectores de pantalla. Solo avisa la elección.
import Icono from "./Icono";
import "./comunes.css";

interface Opcion {
  valor: string;    // lo que se avisa al elegir, ej. "USD"
  etiqueta: string; // lo que se muestra, ej. "USD" o "Todas las monedas"
}

interface FiltroDesplegableProps {
  opciones: Opcion[];
  valor: string;                       // opción elegida actualmente
  onCambiar: (valor: string) => void;  // avisa la opción elegida
  etiquetaAccesible: string;           // descripción para lectores de pantalla, ej. "Filtrar por moneda"
}

function FiltroDesplegable({ opciones, valor, onCambiar, etiquetaAccesible }: FiltroDesplegableProps) {
  return (
    <span className="filtro-desplegable">
      <select value={valor} onChange={(e) => onCambiar(e.target.value)} aria-label={etiquetaAccesible}>
        {opciones.map((opcion) => (
          <option key={opcion.valor} value={opcion.valor}>
            {opcion.etiqueta}
          </option>
        ))}
      </select>
      {/* Flecha dibujada encima del select (la del sistema se oculta en el CSS) */}
      <Icono nombre="abajo" tamano={16} className="filtro-desplegable-flecha" />
    </span>
  );
}

export default FiltroDesplegable
