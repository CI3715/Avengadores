// TasasPantalla.tsx — Pantalla "Tasas de cambio" (Entrega 4): muestra las tasas registradas agrupadas por moneda,
// con su valor, fecha y fuente, y permite registrar una nueva (RF-CAM-03, RF-CAM-06).
// Por ahora tiene el botón "Nueva tasa" y el conteo; la lista de tasas se agrega en el siguiente paso.
import { useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import FormularioTasa from "./FormularioTasa";
import { useTasas } from "../../hooks/useTasas";
import "./tasas.css";

function TasasPantalla() {
  const { tasas, cargando, error, recargar, registrarTasa } = useTasas();
  // true mientras está abierta la ventana "Nueva tasa"
  const [formularioAbierto, setFormularioAbierto] = useState(false);

  // Subtítulo con el número de tasas registradas (no se muestra mientras carga la primera vez)
  const subtitulo =
    cargando && tasas.length === 0
      ? undefined
      : `${tasas.length} ${tasas.length === 1 ? "tasa registrada" : "tasas registradas"}`;

  return (
    <>
      <CabeceraPagina titulo="Tasas de cambio" subtitulo={subtitulo} />

      <div className="page-contenido">
        {/* Botón "Nueva tasa" arriba a la derecha */}
        <div className="tasas-barra">
          <button type="button" className="boton boton--primario" onClick={() => setFormularioAbierto(true)}>
            <Icono nombre="mas" />
            Nueva tasa
          </button>
        </div>

        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}
      </div>

      {/* Ventana "Nueva tasa"; al guardar, el hook recarga la lista */}
      {formularioAbierto && (
        <FormularioTasa onRegistrar={registrarTasa} onCerrar={() => setFormularioAbierto(false)} />
      )}
    </>
  );
}

export default TasasPantalla
