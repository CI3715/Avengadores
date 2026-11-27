// EstadoVacio.tsx — Mensaje para listas vacías: título, descripción y, opcionalmente, una acción (ej. botón "Crear la primera cuenta"). Solo presentación.
import type { ReactNode } from "react";
import "./comunes.css";

interface EstadoVacioProps {
  icono?: ReactNode;
  titulo: string; //texto principal (aun no tienes cuentas)
  descripcion?: string; 
  accion?: ReactNode; //boton u otro componente que represente la acción a realizar (ej. crear la primera cuenta)
}
//
function EstadoVacio({ icono, titulo, descripcion, accion }: EstadoVacioProps) {
  return (
    <div className="estado-vacio">
      {icono}
      <p className="estado-vacio-titulo">{titulo}</p>
      {descripcion && <p className="estado-vacio-descripcion">{descripcion}</p>}
      {accion}
    </div>
  );
}

export default EstadoVacio
