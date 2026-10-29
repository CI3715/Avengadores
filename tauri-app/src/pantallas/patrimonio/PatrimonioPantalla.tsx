// PatrimonioPantalla.tsx — Pantalla "Patrimonio" (Entrega 4): saldo de cada cuenta, subtotal por moneda y total consolidado
// en la moneda base, con las tasas usadas; si falta una tasa, no muestra total y avisa cuál falta (RF-INF-01, RF-CAM-04).
// Por ahora solo tiene la cabecera; el contenido se agrega en los siguientes pasos.
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";

function PatrimonioPantalla() {
  return (
    <>
      <CabeceraPagina titulo="Patrimonio" subtitulo="Todo tu dinero en una sola moneda" />
      <div className="page-contenido" />
    </>
  );
}

export default PatrimonioPantalla
