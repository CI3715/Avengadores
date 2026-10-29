// TasasPantalla.tsx — Pantalla "Tasas de cambio" (Entrega 4): muestra las tasas registradas agrupadas por moneda,
// con su valor, fecha y fuente, y permite registrar una nueva (RF-CAM-03, RF-CAM-06).
// Por ahora solo tiene la cabecera; el contenido se agrega en los siguientes pasos.
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";

function TasasPantalla() {
  return (
    <>
      <CabeceraPagina titulo="Tasas de cambio" subtitulo="Cuánto vale 1 unidad de cada moneda en otra" />
      <div className="page-contenido" />
    </>
  );
}

export default TasasPantalla
