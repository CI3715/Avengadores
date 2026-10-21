// MisCuentasPantalla.tsx — Pantalla inicial "Mis cuentas" (Entrega 2): muestra la lista de cuentas, los subtotales por moneda y el botón "Nueva cuenta". Los datos vienen del núcleo en Rust vía hooks.
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";

function MisCuentasPantalla() {
  return (
    <>
      <CabeceraPagina titulo="Mis cuentas" />
      <div className="page-contenido" />
    </>
  );
}

export default MisCuentasPantalla
