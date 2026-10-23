// MisCuentasPantalla.tsx — Pantalla inicial "Mis cuentas" (Entrega 2): usa useCuentas y muestra ListaCuentas con SubtotalesMoneda, EstadoVacio si no hay cuentas o MensajeError si la carga falla. El botón "Nueva cuenta" abre FormularioNuevaCuenta. Los datos vienen del núcleo en Rust.
import { useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import ListaCuentas from "./ListaCuentas";
import SubtotalesMoneda from "./SubtotalesMoneda";
import FormularioNuevaCuenta from "./FormularioNuevaCuenta";
import { useCuentas } from "../../hooks/useCuentas";
import "./misCuentas.css";

// Arma textos como "1 cuenta" o "3 cuentas" según la cantidad
function plural(cantidad: number, singular: string, plural: string) {
  return `${cantidad} ${cantidad === 1 ? singular : plural}`;
}

interface MisCuentasPantallaProps {
  onAbrirCuenta: (cuentaId: string) => void; // avisa a App qué cuenta abrir en el detalle
}

function MisCuentasPantalla({ onAbrirCuenta }: MisCuentasPantallaProps) {
  const { cuentas, subtotales, cargando, error, recargar, crearCuenta } = useCuentas();
  // true mientras está abierta la ventana "Nueva cuenta"
  const [formularioAbierto, setFormularioAbierto] = useState(false);

  // Al recargar después de crear una cuenta se sigue mostrando la lista anterior, sin parpadeo.
  const cargaInicial = cargando && cuentas.length === 0;

  // Subtítulo de la cabecera, ej. "5 cuentas · 3 monedas" (no se muestra mientras carga la primera vez)
  const subtitulo = cargaInicial
    ? undefined
    : `${plural(cuentas.length, "cuenta", "cuentas")} · ${plural(subtotales.length, "moneda", "monedas")}`;

  // Botón que abre el formulario; se usa arriba de la lista y en el estado vacío con distinto texto
  const botonNuevaCuenta = (texto: string) => (
    <button type="button" className="boton boton--primario" onClick={() => setFormularioAbierto(true)}>
      <Icono nombre="mas" />
      {texto}
    </button>
  );

  return (
    <>
      <CabeceraPagina titulo="Mis cuentas" subtitulo={subtitulo} />

      <div className="page-contenido">
        {/* Botón "Nueva cuenta" arriba a la derecha, solo cuando ya hay cuentas */}
        {cuentas.length > 0 && <div className="mis-cuentas-barra">{botonNuevaCuenta("Nueva cuenta")}</div>}

        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}

        {cargaInicial && <p className="mis-cuentas-cargando">Cargando cuentas…</p>}

        {/* Sin cuentas: mensaje e invitación a crear la primera */}
        {!cargando && !error && cuentas.length === 0 && (
          <section className="tarjeta">
            <EstadoVacio
              titulo="Aún no tienes cuentas"
              descripcion="Crea tu primera cuenta para empezar a llevar el control de tu dinero. Se guarda solo en este dispositivo."
              accion={botonNuevaCuenta("Crear mi primera cuenta")}
            />
          </section>
        )}

        {/* Con cuentas: la lista y, al pie, los subtotales por moneda */}
        {cuentas.length > 0 && (
          <section className="tarjeta panel-cuentas">
            <ListaCuentas cuentas={cuentas} onAbrirCuenta={onAbrirCuenta} />
            <SubtotalesMoneda subtotales={subtotales} />
          </section>
        )}
      </div>

      {/* Ventana "Nueva cuenta"; al crear, el hook recarga la lista */}
      {formularioAbierto && (
        <FormularioNuevaCuenta onCrear={crearCuenta} onCerrar={() => setFormularioAbierto(false)} />
      )}
    </>
  );
}

export default MisCuentasPantalla
