// SideBar.tsx — Barra lateral de navegación: nombre de la app, sección "Espacio personal" (Mis cuentas, Patrimonio,
// Monedas y tasas) y, abajo, el aviso "Primero, tu privacidad.".
// Solo presenta y avisa a App qué pantalla se eligió; no contiene reglas de negocio.
import SideBarButton from "./SideBarButton";
import Icono from "../comunes/Icono";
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
      {/* Marca de la app: logo y nombre "cuentasclaras" ("claras" en otro color) */}
      <div className="sidebar-marca">
        <span className="sidebar-logo">
          <img src={logo} alt="" />
        </span>
        <span className="sidebar-titulo">
          cuentas<span className="sidebar-titulo-acento">claras</span>
        </span>
      </div>

      {/* Espacio personal: lo que se guarda solo en este dispositivo */}
      <div className="sidebar-grupo">
        <p className="sidebar-seccion" id="sidebar-personal">
          Espacio personal
        </p>
        <nav className="sidebar-nav" aria-labelledby="sidebar-personal">
          <SideBarButton
            texto="Mis cuentas"
            icono="billetera"
            activo={pantallaActiva === "mis-cuentas"}
            onClick={() => onNavegar("mis-cuentas")}
          />
          <SideBarButton
            texto="Patrimonio"
            icono="patrimonio"
            activo={pantallaActiva === "patrimonio"}
            onClick={() => onNavegar("patrimonio")}
          />
          <SideBarButton
            texto="Monedas y tasas"
            icono="efectivo"
            activo={pantallaActiva === "tasas"}
            onClick={() => onNavegar("tasas")}
          />
          {/* <SideBarButton
            texto="Estado del servidor"
            icono="servidor"
            activo={pantallaActiva === "estado-servidor"}
            onClick={() => onNavegar("estado-servidor")}
          /> */}
        </nav>
      </div>

      {/* Aviso fijo al pie de la barra: los datos personales no salen del dispositivo */}
      <div className="sidebar-pie">
        {/* Dos columnas: el escudo a la izquierda y los textos a la derecha */}
        <section className="aviso-privacidad">
          <span className="aviso-privacidad-icono">
            <Icono nombre="escudo" tamano={21} />
          </span>
          <div>
            <strong className="aviso-privacidad-titulo">Primero, tu privacidad.</strong>
            <p className="aviso-privacidad-texto">Tus cuentas y movimientos permanecen en este dispositivo.</p>
            <span className="aviso-privacidad-etiqueta">
              <Icono nombre="candado" tamano={12} />
              Datos locales
            </span>
          </div>
        </section>
      </div>
    </aside>
  );
}

export default SideBar
