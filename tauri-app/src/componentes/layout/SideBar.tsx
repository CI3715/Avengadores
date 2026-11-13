// SideBar.tsx — Barra lateral de navegación (Mis cuentas, Estado del servidor, etc.). 
// Solo presenta y avisa a App qué pantalla se eligió; no contiene reglas de negocio.
import SideBarButton from "./SideBarButton";
import logo from "../../assets/dolar-de-saco.svg";
import type { Pantalla } from "../../App";
import "./layout.css";

interface SideBarProps {
  pantallaActiva: Pantalla;
  onNavegar: (pantalla: Pantalla) => void;
}

// Componente SideBar: barra lateral de navegación. Presenta botones para cada pantalla y avisa a App qué pantalla se eligió
function SideBar({ pantallaActiva, onNavegar }: SideBarProps) {
  return (
    <aside className="sidebar">
      {/* Marca de la app: logo y nombre*/}
      <div className="sidebar-marca">
        <span className="sidebar-logo">
          <img src={logo} alt="" />
        </span>
        <span className="sidebar-titulo">Cuentas Claras</span>
      </div>
      {/* Botones de navegación */}
      <nav className="sidebar-nav">
        <SideBarButton
          texto="Mis cuentas"
          icono="billetera"
          activo={pantallaActiva === "mis-cuentas"}
          onClick={() => onNavegar("mis-cuentas")}
        />
        <SideBarButton
          texto="Monedas y tasas"
          icono="efectivo"
          activo={pantallaActiva === "tasas"}
          onClick={() => onNavegar("tasas")}
        />
        <SideBarButton
          texto="Patrimonio"
          icono="patrimonio"
          activo={pantallaActiva === "patrimonio"}
          onClick={() => onNavegar("patrimonio")}
        />
        {/* <SideBarButton
          texto="Estado del servidor"
          icono="servidor"
          activo={pantallaActiva === "estado-servidor"}
          onClick={() => onNavegar("estado-servidor")}
        /> */}
      </nav>
    </aside>
  );
}

export default SideBar
