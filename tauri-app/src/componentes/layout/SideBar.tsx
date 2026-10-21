// SideBar.tsx — Barra lateral de navegación (Mis cuentas, Estado del servidor, etc.). Solo presenta y avisa a App qué pantalla se eligió; no contiene reglas de negocio.
import SideBarButton from "./SideBarButton";
import "./layout.css";

interface sidebarArg{
  titulo: string
}

function SideBar({titulo}: sidebarArg){
  return(
      <div className="sidebar">
          <p>{titulo}</p>
          <SideBarButton />
          <SideBarButton />
      </div>
  );
}

export default SideBar
