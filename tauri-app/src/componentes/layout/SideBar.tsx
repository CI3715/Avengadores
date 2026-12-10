// SideBar.tsx — Barra lateral de navegación: nombre de la app, sección "Espacio personal" (Mis cuentas, Patrimonio,
// Monedas y tasas, Categorías, Presupuestos, Gasto por categoría), sección "Espacio compartido" (Amigos, Grupos y Sincronización; con candado si no hay sesión) y, abajo,
// la opción Copia de seguridad y el aviso "Primero, tu privacidad.".
// Solo presenta y avisa a App qué pantalla se eligió; no contiene reglas de negocio.
import SideBarButton from "./SideBarButton";
import Icono from "../comunes/Icono";
import logo from "../../assets/dolar-de-saco.svg";
import { useSesion } from "../../hooks/useSesion";
import type { Pantalla } from "../../App";

import { useAppVersion } from "../../hooks/useAppVersion.tsx"

import "./layout.css";

interface SideBarProps {
  pantallaActiva: Pantalla;
  onNavegar: (pantalla: Pantalla) => void;
}

// Componente SideBar: barra lateral de navegación. Presenta botones para cada pantalla y avisa a App qué pantalla se eligió
function SideBar({ pantallaActiva, onNavegar }: SideBarProps) {
  // Sin sesión activa, lo compartido lleva candado (se puede entrar y ahí se invita a iniciar sesión)
  const { estado } = useSesion();
  const sinSesion = estado !== "activa";

  const version = useAppVersion();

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
          <SideBarButton
            texto="Categorías"
            icono="carpeta"
            activo={pantallaActiva === "categorias"}
            onClick={() => onNavegar("categorias")}
          />
          <SideBarButton
            texto="Presupuestos"
            icono="recibo"
            activo={pantallaActiva === "presupuestos"}
            onClick={() => onNavegar("presupuestos")}
          />
          <SideBarButton
            texto="Gasto por categoría"
            icono="patrimonio"
            activo={pantallaActiva === "gasto-por-categoria"}
            onClick={() => onNavegar("gasto-por-categoria")}
          />
          <SideBarButton
            texto="Evolución mensual"
            icono="patrimonio"
            activo={pantallaActiva === "evolucion-mensual"}
            onClick={() => onNavegar("evolucion-mensual")}
          />
          {/* <SideBarButton
            texto="Estado del servidor"
            icono="servidor"
            activo={pantallaActiva === "estado-servidor"}
            onClick={() => onNavegar("estado-servidor")}
          /> */}
        </nav>
      </div>

      {/* Espacio compartido: vive en el servidor y requiere sesión y conexión */}
      <div className="sidebar-grupo">
        <p className="sidebar-seccion" id="sidebar-compartido">
          Espacio compartido
        </p>
        <nav className="sidebar-nav" aria-labelledby="sidebar-compartido">
          <SideBarButton
            texto="Amigos"
            icono="amigos"
            activo={pantallaActiva === "amigos"}
            bloqueado={sinSesion}
            onClick={() => onNavegar("amigos")}
          />
          <SideBarButton
            texto="Grupos"
            icono="grupo"
            activo={pantallaActiva === "grupos"}
            bloqueado={sinSesion}
            onClick={() => onNavegar("grupos")}
          />
          <SideBarButton
            texto="Sincronización"
            icono="recargar"
            activo={pantallaActiva === "sincronizacion"}
            bloqueado={sinSesion}
            onClick={() => onNavegar("sincronizacion")}
          />
        </nav>
      </div>

      <div className="sidebar-pie">
        <nav className="sidebar-nav" aria-label="Ajustes de la aplicación">
          <SideBarButton
            texto="Copia de seguridad"
            icono="respaldo"
            activo={pantallaActiva === "configuracion"}
            onClick={() => onNavegar("configuracion")}
          />
        </nav>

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

        <span>version:{version}</span>

      </div>
    </aside>
  );
}

export default SideBar
