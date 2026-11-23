// BandejaVacia.tsx — Mensaje corto con una marca de visto para cuando una sección de "Sincronización" no tiene nada pendiente
// (ej. "No hay partes sin asignar."). Solo presentación.
import Icono from "../../componentes/comunes/Icono";

interface BandejaVaciaProps {
  titulo: string;
  texto: string;
}

function BandejaVacia({ titulo, texto }: BandejaVaciaProps) {
  return (
    <div className="bandeja-vacia">
      <span className="bandeja-vacia-icono">
        <Icono nombre="check" tamano={18} />
      </span>
      <div>
        <strong>{titulo}</strong>
        <p>{texto}</p>
      </div>
    </div>
  );
}

export default BandejaVacia
