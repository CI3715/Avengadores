// SideBarButton.tsx — Botón individual de la barra lateral (ícono + texto).
// Recibe por props el texto, el ícono, si está activo, si lleva candado (pantallas que piden sesión) y el onClick de navegación.
import Icono, { type NombreIcono } from "../comunes/Icono";

interface SideBarButtonProps {
  texto: string;
  icono: NombreIcono;
  activo: boolean;
  bloqueado?: boolean; // true: muestra un candado a la derecha (se puede entrar, pero pide iniciar sesión)
  onClick: () => void;
}

// Componente botón indivudual de la barra lateral (ícono + texto). Recibe por props el texto, el ícono, si está activo y el onClick de navegación.
function SideBarButton({ texto, icono, activo, bloqueado = false, onClick }: SideBarButtonProps) {
  return (
    <button
      type="button"
      // Si está activo se agrega la clase que lo resalta.
      className={activo ? "sidebar-boton sidebar-boton--activo" : "sidebar-boton"}
      onClick={onClick}
      //se indica que este botón representa la página actual si está activo.
      aria-current={activo ? "page" : undefined}
    >
      <Icono nombre={icono} />
      <span>{texto}</span>
      {bloqueado && (
        <span className="sidebar-candado" title="Requiere iniciar sesión">
          <Icono nombre="candado" tamano={12} />
        </span>
      )}
    </button>
  );
}

export default SideBarButton
