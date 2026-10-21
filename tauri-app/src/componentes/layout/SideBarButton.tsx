// SideBarButton.tsx — Botón individual de la barra lateral (ícono + texto). Recibe por props el texto, el ícono, si está activo y el onClick de navegación.
import Icono, { type NombreIcono } from "../comunes/Icono";

interface SideBarButtonProps {
  texto: string;
  icono: NombreIcono;
  activo: boolean;
  onClick: () => void;
}

function SideBarButton({ texto, icono, activo, onClick }: SideBarButtonProps) {
  return (
    <button
      type="button"
      className={activo ? "sidebar-boton sidebar-boton--activo" : "sidebar-boton"}
      onClick={onClick}
      aria-current={activo ? "page" : undefined}
    >
      <Icono nombre={icono} />
      <span>{texto}</span>
    </button>
  );
}

export default SideBarButton
