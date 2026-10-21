// EstadoVacio.tsx — Mensaje para listas vacías: título, descripción y, opcionalmente, una acción (ej. botón "Crear la primera cuenta"). Solo presentación.
import type { ReactNode } from "react";
import "./comunes.css";

interface EstadoVacioProps {
  titulo: string;
  descripcion?: string;
  accion?: ReactNode;
}

function EstadoVacio({ titulo, descripcion, accion }: EstadoVacioProps) {
  return (
    <div className="estado-vacio">
      <p className="estado-vacio-titulo">{titulo}</p>
      {descripcion && <p className="estado-vacio-descripcion">{descripcion}</p>}
      {accion}
    </div>
  );
}

export default EstadoVacio
